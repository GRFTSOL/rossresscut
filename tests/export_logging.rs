//! Integration tests for export lifecycle logging.

mod common;

use std::sync::{Mutex, Once};
use std::thread;
use std::time::{Duration, Instant};

use common::{fixture, temporary_directory, wait_for_ready};
use rossresscut::application::{Application, ExportOptions, ExportStatus};
use rossresscut::domain::time::Timestamp;

static RECORDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct RecordingLogger;

impl log::Log for RecordingLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info && metadata.target().starts_with("rossresscut")
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format!("{} {} {}", record.level(), record.target(), record.args());
        if let Ok(mut records) = RECORDS.lock() {
            records.push(line);
        }
    }

    fn flush(&self) {}
}

static LOGGER: RecordingLogger = RecordingLogger;

fn init_logging() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = log::set_logger(&LOGGER).map(|()| log::set_max_level(log::LevelFilter::Info));
    });
}

fn log_line(needle: &str) -> Option<String> {
    let records = RECORDS.lock().expect("log records");
    records.iter().find(|line| line.contains(needle)).cloned()
}

fn wait_for_export(application: &mut Application) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        application.update();
        if !application.export_status().is_running() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "export did not finish before the deadline: {:?}",
            application.export_status()
        );
        thread::sleep(Duration::from_millis(10));
    }
}

fn ready_application_with_segment() -> Application {
    let mut application = Application::new();
    application.open_media(fixture("sample.mp4"));
    wait_for_ready(&mut application);
    application.set_in_point(Timestamp::ZERO);
    application.set_out_point(Timestamp::from_micros(900_000));
    application.add_segment().expect("add segment");
    application
}

#[test]
fn rejected_export_is_logged_with_output_path() {
    init_logging();
    let directory = temporary_directory("export-log-reject");
    let output = directory.join("rejected.mp4");
    let mut application = Application::new();

    let error = application
        .start_export(output.clone(), ExportOptions::default())
        .expect_err("no media is open");
    assert!(error.to_string().contains("open a media file"));

    let expected = format!("export rejected: output={}", output.display());
    let line = log_line(&expected).expect("rejected export log line");
    assert!(line.starts_with("ERROR "), "unexpected level: {line}");
}

#[test]
fn successful_export_logs_start_and_completion() {
    init_logging();
    let directory = temporary_directory("export-log-ok");
    let output = directory.join("ok.mp4");
    let mut application = ready_application_with_segment();

    application
        .start_export(output.clone(), ExportOptions::default())
        .expect("start export");
    wait_for_export(&mut application);

    assert!(
        matches!(application.export_status(), ExportStatus::Completed { .. }),
        "unexpected export status: {:?}",
        application.export_status()
    );
    let output_text = output.display().to_string();
    assert!(
        log_line(&format!("export started: output={output_text}")).is_some(),
        "missing export start log"
    );
    let completed = log_line(&format!("export completed: output={output_text}"))
        .expect("missing export completion log");
    assert!(completed.contains("stage=single"));
}

#[test]
fn failed_export_logs_stage_exit_status_and_stderr() {
    init_logging();
    let directory = temporary_directory("export-log-fail");
    let output = directory.join("missing-subdir").join("failed.mp4");
    let mut application = ready_application_with_segment();

    application
        .start_export(output.clone(), ExportOptions::default())
        .expect("start export");
    wait_for_export(&mut application);

    assert!(
        matches!(application.export_status(), ExportStatus::Failed { .. }),
        "unexpected export status: {:?}",
        application.export_status()
    );
    let output_text = output.display().to_string();
    let line = log_line(&format!("export failed: output={output_text}"))
        .expect("missing export failure log");
    assert!(line.starts_with("ERROR "), "unexpected level: {line}");
    assert!(line.contains("stage=single"), "missing stage: {line}");
    let (_, detail) = line
        .split_once("error=ffmpeg exited with ")
        .expect("missing exit status in failure log");
    assert!(
        detail.contains(": "),
        "missing FFmpeg stderr in failure log: {line}"
    );
}

#[test]
fn cancelled_export_logs_output_and_stage() {
    init_logging();
    let directory = temporary_directory("export-log-cancel");
    let output = directory.join("cancelled.mp4");
    let mut application = ready_application_with_segment();

    application
        .start_export(output.clone(), ExportOptions::default())
        .expect("start export");
    application.cancel_export();
    wait_for_export(&mut application);

    assert!(matches!(
        application.export_status(),
        ExportStatus::Cancelled
    ));
    let output_text = output.display().to_string();
    assert!(
        log_line(&format!(
            "export cancellation requested: output={output_text}"
        ))
        .is_some(),
        "missing cancellation request log"
    );
    let line = log_line(&format!("export cancelled: output={output_text}"))
        .expect("missing cancellation log");
    assert!(line.starts_with("WARN "), "unexpected level: {line}");
    assert!(line.contains("stage=single"), "missing stage: {line}");
}

#[test]
fn daily_log_path_contains_a_date() {
    let Some(path) = rossresscut::logging::log_file_path() else {
        return;
    };
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    assert!(name.starts_with("rossresscut-"));
    assert!(name.ends_with(".log"));
    assert_eq!(name.len(), "rossresscut-YYYY-MM-DD.log".len());
}
