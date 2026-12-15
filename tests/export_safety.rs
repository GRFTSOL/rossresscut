//! Integration tests for output overwrite protection and incomplete-file cleanup.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use common::{fixture, temporary_directory, wait_for_ready};
use rossresscut::application::{Application, ExportCommandError, ExportOptions, ExportStatus};
use rossresscut::domain::time::Timestamp;

const SENTINEL: &[u8] = b"pre-existing output sentinel";

fn ready_application_with_segment() -> Application {
    let mut application = Application::new();
    application.open_media(fixture("sample.mp4"));
    wait_for_ready(&mut application);
    application.set_in_point(Timestamp::ZERO);
    application.set_out_point(Timestamp::from_micros(900_000));
    application.add_segment().expect("add segment");
    application
}

fn wait_for_export(application: &mut Application) {
    let deadline = Instant::now() + Duration::from_secs(60);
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

fn temporary_outputs(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.contains("rossresscut-part-"))
        })
        .collect()
}

fn assert_no_temporary_outputs(directory: &Path) {
    let leftovers = temporary_outputs(directory);
    assert!(
        leftovers.is_empty(),
        "temporary export files were left behind: {leftovers:?}"
    );
}

fn remove_directory(directory: &Path) {
    if let Err(error) = fs::remove_dir_all(directory) {
        eprintln!("could not remove {}: {error}", directory.display());
    }
}

#[test]
fn existing_output_is_rejected_without_overwrite() {
    let directory = temporary_directory("export-safety-reject");
    let output = directory.join("target.mp4");
    fs::write(&output, SENTINEL).expect("pre-existing output");
    let mut application = ready_application_with_segment();

    let error = application
        .start_export(output.clone(), ExportOptions::default())
        .expect_err("an existing output must not be overwritten silently");
    assert!(
        matches!(&error, ExportCommandError::OutputExists(path) if path == &output),
        "unexpected error: {error}"
    );
    assert!(error.to_string().contains("already exists"));
    assert!(!application.export_status().is_running());
    assert_eq!(fs::read(&output).expect("sentinel remains"), SENTINEL);
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}

#[test]
fn explicit_overwrite_replaces_existing_output() {
    let directory = temporary_directory("export-safety-overwrite");
    let output = directory.join("target.mp4");
    fs::write(&output, SENTINEL).expect("pre-existing output");
    let mut application = ready_application_with_segment();

    application
        .start_export(
            output.clone(),
            ExportOptions {
                overwrite_existing: true,
                ..Default::default()
            },
        )
        .expect("start overwrite export");
    wait_for_export(&mut application);

    match application.export_status() {
        ExportStatus::Completed { output: written } => assert_eq!(written, &output),
        other => panic!("expected a completed export, got {other:?}"),
    }
    let written = fs::read(&output).expect("replaced output");
    assert_ne!(written, SENTINEL);
    assert!(!written.is_empty());
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(&output)
        .output()
        .expect("run ffprobe");
    assert!(
        probe.status.success(),
        "the replaced output is not valid media"
    );
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}

#[test]
fn cancelled_export_keeps_existing_target_and_removes_temporary_output() {
    let directory = temporary_directory("export-safety-cancel-existing");
    let output = directory.join("target.mp4");
    fs::write(&output, SENTINEL).expect("pre-existing output");
    let mut application = ready_application_with_segment();

    application
        .start_export(
            output.clone(),
            ExportOptions {
                overwrite_existing: true,
                ..Default::default()
            },
        )
        .expect("start export");
    application.cancel_export();
    wait_for_export(&mut application);

    assert!(
        matches!(application.export_status(), ExportStatus::Cancelled),
        "unexpected export status: {:?}",
        application.export_status()
    );
    assert_eq!(fs::read(&output).expect("sentinel remains"), SENTINEL);
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}

#[test]
fn cancelled_export_leaves_no_output_when_target_was_missing() {
    let directory = temporary_directory("export-safety-cancel-missing");
    let output = directory.join("target.mp4");
    let mut application = ready_application_with_segment();

    application
        .start_export(output.clone(), ExportOptions::default())
        .expect("start export");
    application.cancel_export();
    wait_for_export(&mut application);

    assert!(
        matches!(application.export_status(), ExportStatus::Cancelled),
        "unexpected export status: {:?}",
        application.export_status()
    );
    assert!(!output.exists(), "cancelled export created the target");
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}

#[test]
fn failed_export_keeps_existing_target_and_removes_temporary_output() {
    let directory = temporary_directory("export-safety-fail");
    // FFmpeg cannot infer an output format from this extension, so the job
    // fails before writing a usable file.
    let output = directory.join("target.unknown");
    fs::write(&output, SENTINEL).expect("pre-existing output");
    let mut application = ready_application_with_segment();

    application
        .start_export(
            output.clone(),
            ExportOptions {
                overwrite_existing: true,
                ..Default::default()
            },
        )
        .expect("start export");
    wait_for_export(&mut application);

    assert!(
        matches!(application.export_status(), ExportStatus::Failed { output: failed, .. } if failed == &output),
        "unexpected export status: {:?}",
        application.export_status()
    );
    assert_eq!(fs::read(&output).expect("sentinel remains"), SENTINEL);
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}

#[test]
fn rename_failure_removes_temporary_output_and_keeps_existing_directory() {
    let directory = temporary_directory("export-safety-rename");
    let output = directory.join("target.mp4");
    fs::create_dir(&output).expect("existing directory at the target path");
    let mut application = ready_application_with_segment();

    application
        .start_export(
            output.clone(),
            ExportOptions {
                overwrite_existing: true,
                ..Default::default()
            },
        )
        .expect("start export");
    wait_for_export(&mut application);

    match application.export_status() {
        ExportStatus::Failed {
            output: failed,
            message,
        } => {
            assert_eq!(failed, &output);
            assert!(
                message.contains("could not move the completed export"),
                "unexpected failure message: {message}"
            );
        }
        other => panic!("expected a failed export, got {other:?}"),
    }
    assert!(output.is_dir(), "the existing target was replaced");
    assert_no_temporary_outputs(&directory);

    remove_directory(&directory);
}
