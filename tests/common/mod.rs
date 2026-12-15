//! Shared helpers for integration tests.
//!
//! Each integration test binary compiles this module separately, so some
//! helpers may not be used by every binary.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rossresscut::application::{Application, OpenState};

/// Returns the absolute path of a fixture under `tests/fixtures`.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Creates a unique temporary directory for one test or test group.
///
/// Tests run in parallel and the clock alone can collide on a fast machine,
/// so a counter keeps every directory distinct.
pub fn temporary_directory(prefix: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "rossresscut-{prefix}-{}-{stamp}-{unique}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).expect("create test directory");
    directory
}

/// Polls `application` until its media becomes ready.
pub fn wait_for_ready(application: &mut Application) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        application.update();
        if matches!(application.state(), OpenState::Ready) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "media did not become ready before the deadline: {:?}",
            application.state()
        );
        thread::sleep(Duration::from_millis(10));
    }
}
