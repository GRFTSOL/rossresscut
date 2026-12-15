//! Native file and directory pickers.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::application::{OpenState, PROJECT_EXTENSION};

use super::RossresscutApp;
use super::i18n::fill;
use super::settings::config_directory;

/// Returns whether `path` names a project file, ignoring extension case.
fn is_project_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(PROJECT_EXTENSION))
}

impl RossresscutApp {
    pub(super) fn poll_file_dialog(&mut self) {
        let Some((purpose, receiver)) = self.file_dialog.take() else {
            return;
        };

        match receiver.try_recv() {
            Ok(Some(mut paths)) => {
                self.reset_scrub();
                self.segment_error = None;
                match purpose {
                    FileDialogPurpose::OpenMedia => match paths.len() {
                        0 => {}
                        1 => self.open_path(paths.remove(0)),
                        _ => self.pending_drop = Some(paths),
                    },
                    FileDialogPurpose::RebindSource => {
                        if let Some(path) = paths.into_iter().next() {
                            self.application.rebind_source(path);
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(TryRecvError::Empty) => {
                self.file_dialog = Some((purpose, receiver));
            }
            Err(TryRecvError::Disconnected) => {
                log::warn!("file dialog thread stopped without a result");
                self.dialog_error = Some(DialogError::Stopped);
            }
        }
    }

    pub(super) fn poll_directory_dialog(&mut self) {
        let Some((target, receiver)) = self.directory_dialog.take() else {
            return;
        };

        match receiver.try_recv() {
            Ok(Some(path)) => match target {
                DirectoryTarget::Export => {
                    self.settings.export_directory = path.display().to_string();
                    self.settings.export_to_source_dir = false;
                    self.export_error = None;
                }
                DirectoryTarget::Project => {
                    self.settings.project_directory = path.display().to_string();
                    self.settings.project_to_source_dir = false;
                    self.project_error = None;
                }
            },
            Ok(None) => {}
            Err(TryRecvError::Empty) => {
                self.directory_dialog = Some((target, receiver));
            }
            Err(TryRecvError::Disconnected) => {
                log::warn!("directory dialog thread stopped without a result");
                self.dialog_error = Some(DialogError::Stopped);
            }
        }
    }

    pub(super) fn start_directory_dialog(&mut self, target: DirectoryTarget) {
        if self.directory_dialog.is_some() {
            return;
        }
        self.dialog_error = None;

        let (sender, receiver) = mpsc::channel();
        let spawn = thread::Builder::new()
            .name("directory-dialog".to_owned())
            .spawn(move || {
                let path = pick_directory();
                if sender.send(path).is_err() {
                    log::debug!("directory dialog result discarded: the window is closing");
                }
            });

        match spawn {
            Ok(_handle) => {
                self.directory_dialog = Some((target, receiver));
            }
            Err(error) => {
                log::error!("failed to start the directory dialog thread: {error}");
                self.dialog_error = Some(DialogError::Failed(error.to_string()));
            }
        }
    }

    pub(super) fn start_batch_file_dialog(&mut self) {
        if self.batch_file_dialog.is_some() {
            return;
        }
        self.dialog_error = None;

        let (sender, receiver) = mpsc::channel();
        let spawn = thread::Builder::new()
            .name("batch-file-dialog".to_owned())
            .spawn(move || {
                let paths = pick_media_files();
                if sender.send(paths).is_err() {
                    log::debug!("batch file dialog result discarded: the window is closing");
                }
            });

        match spawn {
            Ok(_handle) => self.batch_file_dialog = Some(receiver),
            Err(error) => {
                log::error!("failed to start the batch file dialog thread: {error}");
                self.dialog_error = Some(DialogError::Failed(error.to_string()));
            }
        }
    }

    pub(super) fn poll_batch_file_dialog(&mut self) {
        let Some(receiver) = self.batch_file_dialog.take() else {
            return;
        };
        match receiver.try_recv() {
            Ok(Some(files)) => {
                self.application.append_batch_files(files);
                self.batch_panel_open = true;
                self.dialog_error = None;
            }
            Ok(None) => {}
            Err(TryRecvError::Empty) => self.batch_file_dialog = Some(receiver),
            Err(TryRecvError::Disconnected) => {
                log::warn!("batch file dialog thread stopped without a result");
                self.dialog_error = Some(DialogError::Stopped);
            }
        }
    }

    pub(super) fn start_file_dialog(&mut self, purpose: FileDialogPurpose) {
        if self.file_dialog.is_some() {
            return;
        }
        self.dialog_error = None;

        let (sender, receiver) = mpsc::channel();
        let spawn = thread::Builder::new()
            .name("file-dialog".to_owned())
            .spawn(move || {
                let paths = match purpose {
                    FileDialogPurpose::OpenMedia => pick_media_files(),
                    FileDialogPurpose::RebindSource => pick_media_file().map(|path| vec![path]),
                };
                if sender.send(paths).is_err() {
                    log::debug!("file dialog result discarded: the window is closing");
                }
            });

        match spawn {
            Ok(_handle) => {
                self.file_dialog = Some((purpose, receiver));
            }
            Err(error) => {
                log::error!("failed to start the file dialog thread: {error}");
                self.dialog_error = Some(DialogError::Failed(error.to_string()));
            }
        }
    }

    /// Returns where autosave and the project dialog write for `source`.
    pub(super) fn project_path_for(&self, source: &Path) -> PathBuf {
        let stem = source.file_stem().map_or_else(
            || "project".to_owned(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let file_name = format!("{stem}.{PROJECT_EXTENSION}");

        let directory = if self.settings.project_to_source_dir {
            source.parent().map(Path::to_path_buf)
        } else if !self.settings.project_directory.is_empty() {
            Some(PathBuf::from(&self.settings.project_directory))
        } else {
            config_directory().map(|directory| directory.join("rossresscut").join("projects"))
        };

        match directory {
            Some(directory) => directory.join(file_name),
            None => PathBuf::from(file_name),
        }
    }

    pub(super) fn start_project_dialog(&mut self, mode: ProjectDialogMode) {
        if self.project_dialog.is_some() {
            return;
        }
        self.dialog_error = None;

        let default = self
            .application
            .timeline()
            .source()
            .map(|source| self.project_path_for(source))
            .unwrap_or_else(|| PathBuf::from("project"));
        let (sender, receiver) = mpsc::channel();
        let spawn = thread::Builder::new()
            .name("project-dialog".to_owned())
            .spawn(move || {
                let path = match mode {
                    ProjectDialogMode::Open => pick_project_file(),
                    ProjectDialogMode::Save => pick_project_save_path(&default),
                };
                if sender.send(path).is_err() {
                    log::debug!("project dialog result discarded: the window is closing");
                }
            });

        match spawn {
            Ok(_handle) => self.project_dialog = Some((mode, receiver)),
            Err(error) => {
                log::error!("failed to start the project dialog thread: {error}");
                self.dialog_error = Some(DialogError::Failed(error.to_string()));
            }
        }
    }

    pub(super) fn poll_project_dialog(&mut self) {
        let Some((mode, receiver)) = self.project_dialog.take() else {
            return;
        };

        match receiver.try_recv() {
            Ok(Some(path)) => match mode {
                ProjectDialogMode::Open => self.open_project_file(path),
                ProjectDialogMode::Save => self.save_project_file(path),
            },
            Ok(None) => {}
            Err(TryRecvError::Empty) => self.project_dialog = Some((mode, receiver)),
            Err(TryRecvError::Disconnected) => {
                log::warn!("project dialog thread stopped without a result");
                self.dialog_error = Some(DialogError::Stopped);
            }
        }
    }

    /// Opens `path` as a project when it uses the project extension, otherwise
    /// as a media file.
    pub(super) fn open_path(&mut self, path: PathBuf) {
        if is_project_path(&path) {
            self.open_project_file(path);
        } else {
            self.open_media_file(path);
        }
    }

    pub(super) fn open_media_file(&mut self, path: PathBuf) {
        self.reset_scrub();
        self.segment_error = None;
        self.stream_selection = None;
        self.detach_project();
        self.application.open_media(path);
    }

    fn open_project_file(&mut self, path: PathBuf) {
        match self.application.load_project(&path) {
            Ok(()) => {
                self.project_error = None;
                self.project_file = Some(path);
                self.stream_selection = None;
                // The probe bumps the revision again; take the baseline
                // once the media is ready.
                self.awaiting_project_baseline = true;
                self.reset_scrub();
                self.segment_error = None;
                self.sync_segment_inputs();
                self.last_autosave_revision = self.application.timeline_revision();
            }
            Err(error) => {
                let strings = self.strings();
                self.project_error =
                    Some(fill(&strings.project_load_failed, &[&error.to_string()]));
            }
        }
    }

    fn save_project_file(&mut self, path: PathBuf) {
        match self.application.save_project(&path) {
            Ok(()) => {
                self.project_error = None;
                self.project_file = Some(path);
                self.saved_revision = self.application.timeline_revision();
                self.reset_scrub();
                self.segment_error = None;
                self.sync_segment_inputs();
                self.last_autosave_revision = self.application.timeline_revision();
            }
            Err(error) => {
                let strings = self.strings();
                self.project_error =
                    Some(fill(&strings.project_save_failed, &[&error.to_string()]));
            }
        }
    }

    /// Writes the timeline to its project file when autosave is due.
    ///
    /// Edits are coalesced: a save happens at most once every two seconds and
    /// only after the timeline revision changed.
    pub(super) fn autosave_project(&mut self) {
        if !self.settings.autosave_projects {
            return;
        }
        let revision = self.application.timeline_revision();
        if revision == self.last_autosave_revision {
            return;
        }

        let now = Instant::now();
        if let Some(last) = self.last_autosave_at
            && now.duration_since(last) < Duration::from_secs(2)
        {
            return;
        }

        let Some(path) = self
            .application
            .timeline()
            .source()
            .map(|source| self.project_path_for(source))
        else {
            return;
        };

        match self.application.save_project(&path) {
            Ok(()) => {
                self.last_autosave_revision = revision;
                self.last_autosave_at = Some(now);
            }
            Err(error) => log::warn!("{error}"),
        }
    }

    /// Forgets the project binding after importing a plain media file.
    pub(super) fn detach_project(&mut self) {
        self.project_file = None;
        self.saved_revision = 0;
        self.awaiting_project_baseline = false;
    }

    /// Takes the saved-revision baseline once a loaded project is ready.
    pub(super) fn sync_project_baseline(&mut self) {
        if !self.awaiting_project_baseline
            || matches!(
                self.application.state(),
                OpenState::Probing { .. } | OpenState::Empty
            )
        {
            return;
        }
        self.saved_revision = self.application.timeline_revision();
        self.awaiting_project_baseline = false;
    }

    /// Returns whether closing would lose edits to a bound project file.
    pub(super) fn has_unsaved_project(&self) -> bool {
        self.project_file.is_some()
            && !self.awaiting_project_baseline
            && self.application.timeline_revision() != self.saved_revision
    }

    /// Closes the media, asking to save a bound project first.
    pub(super) fn request_close_media(&mut self) {
        if matches!(self.application.state(), OpenState::Empty) {
            return;
        }
        if self.has_unsaved_project() {
            self.pending_close = Some(CloseIntent::Media);
            self.project_error = None;
        } else {
            self.close_media_now();
        }
    }

    fn close_media_now(&mut self) {
        self.application.close_media();
        self.reset_scrub();
        self.segment_error = None;
        self.detach_project();
    }

    /// Saves or discards pending edits, then performs the requested close.
    pub(super) fn finish_close(
        &mut self,
        intent: CloseIntent,
        save: bool,
        context: &egui::Context,
    ) {
        if save {
            let Some(path) = self.project_file.clone() else {
                self.project_error = Some("no project file to save".to_owned());
                return;
            };
            if let Err(error) = self.application.save_project(&path) {
                self.project_error = Some(error.to_string());
                return;
            }
            self.saved_revision = self.application.timeline_revision();
        }

        self.pending_close = None;
        self.project_error = None;
        match intent {
            CloseIntent::Media => self.close_media_now(),
            CloseIntent::Application => {
                self.allow_close = true;
                context.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

pub(super) enum DialogError {
    Failed(String),
    Stopped,
}

/// What the media dialog should do with the chosen path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileDialogPurpose {
    OpenMedia,
    RebindSource,
}

/// Which setting a directory picker writes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DirectoryTarget {
    Export,
    Project,
}

/// Whether the project dialog opens an existing file or picks a save path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProjectDialogMode {
    Open,
    Save,
}

/// What the user asked to close while a project has unsaved edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CloseIntent {
    Media,
    Application,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
const MEDIA_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "mov", "avi", "wmv", "ts", "m2ts", "webm", "flv", "mpg", "mpeg", "m4v", "mp3",
    "aac", "flac", "wav", "ogg", "opus", "mka", "srt", "ass",
];

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn pick_media_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Media files", MEDIA_EXTENSIONS)
        .pick_file()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(super) fn pick_media_file() -> Option<PathBuf> {
    None
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn pick_media_files() -> Option<Vec<PathBuf>> {
    rfd::FileDialog::new()
        .add_filter("Media files", MEDIA_EXTENSIONS)
        .pick_files()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(super) fn pick_media_files() -> Option<Vec<PathBuf>> {
    None
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn pick_project_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Project files", &[crate::application::PROJECT_EXTENSION])
        .pick_file()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(super) fn pick_project_file() -> Option<PathBuf> {
    None
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn pick_project_save_path(default: &std::path::Path) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Project files", &[crate::application::PROJECT_EXTENSION])
        .set_file_name(format!(
            "{}.{}",
            default
                .file_stem()
                .map_or("project", |stem| stem.to_str().unwrap_or("project")),
            crate::application::PROJECT_EXTENSION
        ))
        .save_file()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(super) fn pick_project_save_path(default: &std::path::Path) -> Option<PathBuf> {
    let _ = default;
    None
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn pick_directory() -> Option<PathBuf> {
    rfd::FileDialog::new().pick_folder()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub(super) fn pick_directory() -> Option<PathBuf> {
    None
}
