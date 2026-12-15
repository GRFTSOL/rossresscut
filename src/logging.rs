//! Process-wide logging setup.
//!
//! Only the binary installs a logger. Library code emits records through the
//! `log` macros, which keeps tests and future non-GUI front ends in control of
//! where log output goes.

use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use env_logger::Env;

/// Maximum number of log lines kept in memory for the diagnostics window.
const SESSION_LOG_LIMIT: usize = 500;

static SESSION_LOG: LazyLock<Mutex<SessionLog>> =
    LazyLock::new(|| Mutex::new(SessionLog::default()));

/// Recent lines written during the current run.
#[derive(Default)]
struct SessionLog {
    lines: VecDeque<String>,
}

impl SessionLog {
    fn push(&mut self, line: String) {
        while self.lines.len() >= SESSION_LOG_LIMIT {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }
}

/// Installs the global logger.
///
/// The default filter keeps this crate at `info` and dependencies at `warn`,
/// which avoids forwarding runtime chatter from GUI dependencies to stderr.
/// The `RUST_LOG` environment variable overrides the default.
/// Returns an error if a logger has already been installed for this process.
pub fn init() -> Result<(), log::SetLoggerError> {
    let mut builder =
        env_logger::Builder::from_env(Env::default().default_filter_or("warn,rossresscut=info"));
    builder.target(env_logger::Target::Pipe(Box::new(Tee {
        file: open_log_file(),
    })));
    builder.try_init()
}

/// Returns the log lines captured during the current run, oldest first.
pub fn session_log() -> Vec<String> {
    match SESSION_LOG.lock() {
        Ok(session) => session.lines.iter().cloned().collect(),
        Err(poisoned) => poisoned.into_inner().lines.iter().cloned().collect(),
    }
}

/// Writes to stderr, the daily log file, and the in-memory session tail.
///
/// The release build is a GUI subsystem binary with no console, so stderr is
/// invisible there; the file is what makes a bug report possible, and the
/// memory tail feeds the diagnostics window without reading the file back.
struct Tee {
    file: Option<std::fs::File>,
}

impl Write for Tee {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let _ = std::io::stderr().write_all(buffer);
        record_session(buffer);
        if let Some(file) = &mut self.file {
            file.write_all(buffer)?;
        }
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let _ = std::io::stderr().flush();
        if let Some(file) = &mut self.file {
            file.flush()?;
        }
        Ok(())
    }
}

/// Records complete lines from one log write in the session tail.
fn record_session(buffer: &[u8]) {
    let text = String::from_utf8_lossy(buffer);
    let mut session = match SESSION_LOG.lock() {
        Ok(session) => session,
        Err(poisoned) => poisoned.into_inner(),
    };
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        session.push(line.to_owned());
    }
}

/// Opens today's log file, appending to earlier runs from the same day.
fn open_log_file() -> Option<std::fs::File> {
    let path = log_file_path()?;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .ok()
}

/// Path of today's log file next to the crash report.
pub fn log_file_path() -> Option<PathBuf> {
    log_file_path_at(SystemTime::now())
}

fn log_file_path_at(time: SystemTime) -> Option<PathBuf> {
    state_directory().map(|directory| directory.join(log_file_name(time)))
}

/// Builds the daily log file name from the UTC date.
fn log_file_name(time: SystemTime) -> String {
    let (year, month, day, _) = utc_parts(time);
    format!("rossresscut-{year:04}-{month:02}-{day:02}.log")
}

/// Records unhandled panics in `crash.log` under the user state directory.
///
/// A GUI build has no console, so a panic after startup would otherwise leave
/// no trace: the process disappears and the user has nothing to report. The
/// report also goes to stderr for development shells and to the logger.
///
/// Nothing in the hook may panic; every write is best-effort.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let report = format!(
            "---- {} rossresscut {} ----\n{info}\n{}\n",
            format_utc(SystemTime::now()),
            env!("CARGO_PKG_VERSION"),
            std::backtrace::Backtrace::force_capture(),
        );
        log::error!("panic: {info}");
        if let Some(path) = crash_log_path() {
            let _ = append_report(&path, &report);
        }
        let _ = std::io::stderr().write_all(report.as_bytes());
    }));
}

/// Path of the crash log, for documentation and issue reports.
pub fn crash_log_path() -> Option<PathBuf> {
    state_directory().map(|directory| directory.join("crash.log"))
}

/// Appends `report` to `path`, creating the directory when needed.
fn append_report(path: &Path, report: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(report.as_bytes())
}

/// Per-user state directory for logs and crash reports.
///
/// Windows uses `%LOCALAPPDATA%\rossresscut`; other platforms follow the XDG
/// state directory (`$XDG_STATE_HOME` or `~/.local/state`).
fn state_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("rossresscut"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("state"))
            })
            .map(|base| base.join("rossresscut"))
    }
}

/// Returns the UTC date components and seconds since midnight.
fn utc_parts(time: SystemTime) -> (i64, u32, u32, u64) {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let days = i64::try_from(seconds / 86_400).unwrap_or(i64::MAX);
    let seconds_of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    (year, month, day, seconds_of_day)
}

/// Formats `time` as `YYYY-MM-DDTHH:MM:SSZ`.
///
/// A crash report needs a readable timestamp, and adding a date/time crate for
/// one line is not worth it.
fn format_utc(time: SystemTime) -> String {
    let (year, month, day, seconds_of_day) = utc_parts(time);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds_of_day / 3_600,
        (seconds_of_day % 3_600) / 60,
        seconds_of_day % 60,
    )
}

/// Converts days since 1970-01-01 into a civil date.
///
/// Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn formats_the_unix_epoch() {
        assert_eq!(format_utc(UNIX_EPOCH), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn formats_a_known_timestamp() {
        let time = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        assert_eq!(format_utc(time), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn formats_a_leap_day() {
        let time = UNIX_EPOCH + Duration::from_secs(1_709_164_800);
        assert_eq!(format_utc(time), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn names_log_files_by_utc_date() {
        assert_eq!(log_file_name(UNIX_EPOCH), "rossresscut-1970-01-01.log");
        assert_eq!(
            log_file_name(UNIX_EPOCH + Duration::from_secs(1_709_164_800)),
            "rossresscut-2024-02-29.log"
        );
    }

    #[test]
    fn records_complete_lines_in_the_session_tail() {
        record_session(b"first line\nsecond line\n\n");

        let lines = session_log();
        assert!(lines.iter().any(|line| line == "first line"));
        assert!(lines.iter().any(|line| line == "second line"));
        assert!(!lines.iter().any(String::is_empty));
    }

    #[test]
    fn keeps_only_the_newest_session_lines() {
        let mut session = SessionLog::default();
        for index in 0..(SESSION_LOG_LIMIT + 5) {
            session.push(format!("line {index}"));
        }

        assert_eq!(session.lines.len(), SESSION_LOG_LIMIT);
        assert_eq!(session.lines.front().map(String::as_str), Some("line 5"));
        let last = format!("line {}", SESSION_LOG_LIMIT + 4);
        assert_eq!(
            session.lines.back().map(String::as_str),
            Some(last.as_str())
        );
    }

    #[test]
    fn crash_log_lives_under_the_state_directory() {
        let Some(path) = crash_log_path() else {
            return;
        };
        assert!(path.ends_with(Path::new("rossresscut").join("crash.log")));
    }

    #[test]
    fn log_file_lives_under_the_state_directory() {
        let Some(path) = log_file_path_at(UNIX_EPOCH) else {
            return;
        };
        assert!(path.ends_with(Path::new("rossresscut").join("rossresscut-1970-01-01.log")));
    }
}
