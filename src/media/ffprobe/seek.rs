//! Probing where an input seek actually lands.
//!
//! Stream copy can only start at a seekable point. Matroska often stores
//! sparse cue points, so `-ss <keyframe>` can land on an earlier keyframe and
//! copy content from before the requested position. The smart-cut planner
//! probes the landing point before choosing a copy boundary.

use std::path::Path;
use std::process::Stdio;

use crate::domain::time::Timestamp;
use crate::media::process;

use super::ProbeError;

/// Returns the first video packet timestamp after `ffmpeg -ss position`.
///
/// `None` means the probe produced no packet (an unreadable seek or an empty
/// stream). The seek target is not accounted for: the returned timestamp is on
/// the source timeline because the probe passes `-copyts`.
pub fn probe_seek_start(
    path: &Path,
    stream_index: usize,
    position: Timestamp,
) -> Result<Option<Timestamp>, ProbeError> {
    let mut ffmpeg = process::command("ffmpeg", process::CommandPurpose::Probe);
    ffmpeg
        .arg("-nostdin")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-ss")
        .arg(format_seconds(position))
        .arg("-copyts")
        .arg("-i")
        .arg(path)
        .arg("-map")
        .arg(format!("0:{stream_index}"))
        .arg("-frames:v")
        .arg("1")
        .arg("-c")
        .arg("copy")
        // `framecrc` reports the packet timestamps in the stream time base
        // without a container timecode scale, so the landing keeps its full
        // precision. Matroska rounds to 1 ms and NUT shifts the first packets
        // by their negative DTS.
        .arg("-f")
        .arg("framecrc")
        .arg("pipe:1")
        .stderr(Stdio::null());

    let output = ffmpeg.output().map_err(|source| ProbeError::Spawn {
        path: path.to_path_buf(),
        source,
    })?;
    if !output.status.success() {
        return Ok(None);
    }
    let stdout = String::from_utf8(output.stdout).map_err(|source| ProbeError::OutputNotUtf8 {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(parse_framecrc_pts(&stdout))
}

/// Parses the first packet timestamp from `ffmpeg -f framecrc` output.
///
/// The header carries the stream time base; each data row starts with the
/// output stream index, then DTS, PTS, duration, size and a hash. Presentation
/// timestamps are what the planner needs because `-ss` lands on a decoded
/// frame.
fn parse_framecrc_pts(output: &str) -> Option<Timestamp> {
    let mut time_base: Option<(i64, i64)> = None;
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("#tb 0:") {
            let (numerator, denominator) = rest.trim().split_once('/')?;
            time_base = Some((
                numerator.trim().parse().ok()?,
                denominator.trim().parse().ok()?,
            ));
            continue;
        }
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut fields = line.split(',');
        if fields.next()?.trim() != "0" {
            continue;
        }
        let _dts = fields.next()?;
        let pts: i64 = fields.next()?.trim().parse().ok()?;
        let (numerator, denominator) = time_base?;
        return ticks_to_timestamp(pts, numerator, denominator);
    }
    None
}

/// Converts stream ticks to microseconds, rounding to the nearest one.
fn ticks_to_timestamp(ticks: i64, numerator: i64, denominator: i64) -> Option<Timestamp> {
    if denominator <= 0 {
        return None;
    }
    let numerator = i128::from(ticks) * i128::from(numerator) * 1_000_000;
    let denominator = i128::from(denominator);
    let rounded = if numerator >= 0 {
        (numerator + denominator / 2) / denominator
    } else {
        (numerator - denominator / 2) / denominator
    };
    i64::try_from(rounded).ok().map(Timestamp::from_micros)
}

/// Formats a timestamp as decimal seconds with microsecond precision.
fn format_seconds(timestamp: Timestamp) -> String {
    let micros = timestamp.micros();
    let sign = if micros < 0 { "-" } else { "" };
    let absolute = micros.unsigned_abs();
    let seconds = absolute / 1_000_000;
    let fraction = absolute % 1_000_000;
    format!("{sign}{seconds}.{fraction:06}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_microsecond_precision() {
        assert_eq!(
            format_seconds(Timestamp::from_micros(1_234_567)),
            "1.234567"
        );
        assert_eq!(format_seconds(Timestamp::from_micros(0)), "0.000000");
    }

    #[test]
    fn parses_framecrc_pts_in_stream_timebase() {
        let output = "#tb 0: 1/10000000\n\
                      0,   36367000,   37037000,   333667,    34976, 0x6935096b\n";
        assert_eq!(
            parse_framecrc_pts(output),
            Some(Timestamp::from_micros(3_703_700))
        );
    }

    #[test]
    fn rounds_framecrc_ticks_to_the_nearest_microsecond() {
        let output = "#tb 0: 1/10000000\n\
                      0,    -446997,     220337,   333667,    34976, 0x33d852fe\n";
        assert_eq!(
            parse_framecrc_pts(output),
            Some(Timestamp::from_micros(22_034))
        );
    }

    #[test]
    fn returns_none_without_a_packet_row() {
        let output = "#tb 0: 1/90000\n#codec_id 0: h264\n";
        assert_eq!(parse_framecrc_pts(output), None);
    }
}
