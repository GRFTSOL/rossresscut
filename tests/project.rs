//! Project persistence and container chapters.
//!
//! Uses the synthetic fixtures so the real FFprobe path is exercised.

mod common;

use std::fs;

use common::{fixture, temporary_directory, wait_for_ready};
use rossresscut::application::{Application, OpenState};
use rossresscut::domain::time::Timestamp;

#[test]
fn creates_segments_from_container_chapters() {
    let mut application = Application::new();
    application.open_media(fixture("sample.mkv"));
    wait_for_ready(&mut application);

    let segments: Vec<_> = application.timeline().segments().to_vec();
    assert_eq!(segments.len(), 2, "one segment per container chapter");

    // FFprobe versions disagree on Matroska's negative container start time
    // (0 or about -23ms), so the normalized first chapter start may be a few
    // milliseconds past zero. The chapter boundary and the duration clamp are
    // the stable parts.
    assert!(
        segments[0].start().micros() <= 100_000,
        "the first chapter should start at (or within a fraction of) zero, got {:?}",
        segments[0].start()
    );
    assert_eq!(segments[0].end(), segments[1].start());
    // The second chapter ends at 2s but the container is 1.904s long.
    assert_eq!(segments[1].end(), Timestamp::from_micros(1_904_000));

    assert_eq!(application.chapter_title(segments[0].id()), Some("Opening"));
    assert_eq!(application.chapter_title(segments[1].id()), Some("Closing"));
}

#[test]
fn media_without_chapters_starts_empty() {
    let mut application = Application::new();
    application.open_media(fixture("sample.mp4"));
    wait_for_ready(&mut application);

    assert!(application.timeline().segments().is_empty());
}

#[test]
fn saves_and_restores_chapter_titles() {
    let directory = temporary_directory("project");
    let project = directory.join("clip.rrc");

    let mut application = Application::new();
    application.open_media(fixture("sample.mkv"));
    wait_for_ready(&mut application);
    let first = application.timeline().segments()[0].id();
    application.set_chapter_title(first, "Custom opening".to_owned());
    application.save_project(&project).expect("save project");

    let text = fs::read_to_string(&project).expect("read project");
    assert!(text.contains("chapter_title = \"Custom opening\""));

    let mut restored = Application::new();
    restored.load_project(&project).expect("load project");
    wait_for_ready(&mut restored);
    assert_eq!(
        restored.chapter_title(first),
        Some("Custom opening"),
        "chapter title should survive a project round trip"
    );
    assert_eq!(restored.timeline().segments().len(), 2);

    if let Err(error) = fs::remove_dir_all(&directory) {
        eprintln!("could not remove {}: {error}", directory.display());
    }
}

#[test]
fn a_project_with_a_missing_source_keeps_segments_and_can_rebind() {
    let directory = temporary_directory("project-rebind");
    let source = directory.join("source.mp4");
    fs::copy(fixture("sample.mp4"), &source).expect("copy fixture");
    let project = directory.join("clip.rrc");

    let mut original = Application::new();
    original.open_media(source.clone());
    wait_for_ready(&mut original);
    original.set_in_point(Timestamp::from_micros(100_000));
    original.set_out_point(Timestamp::from_micros(600_000));
    original.add_segment().expect("add segment");
    let expected = original.timeline().segments().to_vec();
    original.save_project(&project).expect("save project");
    assert!(!expected.is_empty());

    fs::remove_file(&source).expect("remove source");
    let mut restored = Application::new();
    restored.load_project(&project).expect("load project");
    assert!(matches!(restored.state(), OpenState::Failed { .. }));
    assert_eq!(restored.timeline().segments(), expected.as_slice());
    assert_eq!(restored.missing_project_source(), Some(source.as_path()));

    let replacement = fixture("sample.mp4");
    restored.rebind_source(replacement.clone());
    wait_for_ready(&mut restored);
    assert_eq!(restored.timeline().segments(), expected.as_slice());
    assert_eq!(restored.timeline().source(), Some(replacement.as_path()));
    fs::remove_dir_all(&directory).ok();
}
