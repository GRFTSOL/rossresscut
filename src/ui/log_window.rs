//! Current-run log viewer and diagnostic summary window.

use eframe::egui;

use crate::application::{ExportStatus, OpenState};
use crate::logging;

use super::RossresscutApp;

impl RossresscutApp {
    /// Renders the log and diagnostics window for the current run.
    pub(super) fn log_window(&mut self, context: &egui::Context) {
        if !self.log_window_open {
            return;
        }
        let strings = self.strings();
        let mut open = self.log_window_open;
        let log_path = logging::log_file_path()
            .map_or_else(|| "-".to_owned(), |path| path.display().to_string());
        let crash_path = logging::crash_log_path()
            .map_or_else(|| "-".to_owned(), |path| path.display().to_string());
        let recent_error = self.recent_error_text();
        let log_lines = logging::session_log();
        let mut copy_error = false;
        let mut copy_diagnostics = false;

        egui::Window::new(strings.logs_and_diagnostics.as_str())
            .id(egui::Id::unique("log_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size(egui::vec2(760.0, 460.0))
            .show(context, |ui| {
                egui::Grid::new("log_paths")
                    .num_columns(2)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(strings.log_file.as_str());
                        ui.add(
                            egui::Label::new(egui::RichText::new(&log_path).monospace())
                                .wrap()
                                .selectable(true),
                        );
                        ui.end_row();
                        ui.label(strings.crash_log.as_str());
                        ui.add(
                            egui::Label::new(egui::RichText::new(&crash_path).monospace())
                                .wrap()
                                .selectable(true),
                        );
                        ui.end_row();
                    });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            recent_error.is_some(),
                            egui::Button::new(strings.copy_recent_error.as_str()),
                        )
                        .clicked()
                    {
                        copy_error = true;
                    }
                    if ui.button(strings.copy_diagnostics.as_str()).clicked() {
                        copy_diagnostics = true;
                    }
                });
                ui.separator();
                ui.label(
                    egui::RichText::new(strings.session_log_hint.as_str())
                        .small()
                        .weak(),
                );
                if log_lines.is_empty() {
                    ui.label(strings.no_log_entries.as_str());
                    return;
                }
                let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
                egui::ScrollArea::both()
                    .id_salt("session_log")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show_rows(ui, row_height, log_lines.len(), |ui, range| {
                        for index in range {
                            let line = log_lines[index].as_str();
                            ui.add(
                                egui::Label::new(egui::RichText::new(line).monospace())
                                    .wrap_mode(egui::TextWrapMode::Extend)
                                    .selectable(true),
                            );
                        }
                    });
            });

        if copy_error && let Some(error) = recent_error.as_deref() {
            context.copy_text(error.to_owned());
        }
        if copy_diagnostics {
            context.copy_text(self.diagnostic_summary(recent_error.as_deref()));
        }
        self.log_window_open = open;
    }

    /// Returns the most recent user-visible error, when one exists.
    pub(super) fn recent_error_text(&self) -> Option<String> {
        if let Some(error) = &self.export_error {
            return Some(error.clone());
        }
        if let ExportStatus::Failed { output, message } = self.application.export_status() {
            return Some(format!("export failed ({}): {message}", output.display()));
        }
        if let Some(error) = &self.project_error {
            return Some(error.clone());
        }
        if let Some(error) = &self.segment_error {
            return Some(error.clone());
        }
        if let OpenState::Failed { path, message } = self.application.state() {
            return Some(format!("opening {}: {message}", path.display()));
        }
        None
    }

    /// Builds a compact, copyable diagnostic summary.
    fn diagnostic_summary(&self, recent_error: Option<&str>) -> String {
        let mut lines = vec![
            format!("version={}", env!("CARGO_PKG_VERSION")),
            format!(
                "platform={}/{}",
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
        ];
        if let Some(path) = logging::log_file_path() {
            lines.push(format!("log_file={}", path.display()));
        }
        if let Some(path) = logging::crash_log_path() {
            lines.push(format!("crash_log={}", path.display()));
        }
        if let Some(decoder) = self.application.decoder_name() {
            lines.push(format!("preview_decoder={decoder}"));
        }
        lines.push(format!("export_status={}", self.export_status_label()));
        if let Some(error) = recent_error {
            lines.push(format!("last_error={error}"));
        }
        lines.join("\n")
    }

    fn export_status_label(&self) -> String {
        match self.application.export_status() {
            ExportStatus::Idle => "idle".to_owned(),
            ExportStatus::Running { output, .. } => {
                format!("running ({})", output.display())
            }
            ExportStatus::Completed { output } => {
                format!("completed ({})", output.display())
            }
            ExportStatus::Failed { output, .. } => {
                format!("failed ({})", output.display())
            }
            ExportStatus::Cancelled => "cancelled".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_summary_has_stable_fields() {
        let app = RossresscutApp::default();
        let summary = app.diagnostic_summary(Some("boom"));

        assert!(summary.contains(&format!("version={}", env!("CARGO_PKG_VERSION"))));
        assert!(summary.contains("platform="));
        assert!(summary.contains("export_status=idle"));
        assert!(summary.contains("last_error=boom"));
    }

    #[test]
    fn recent_error_reports_the_validation_message() {
        let mut app = RossresscutApp::default();
        assert!(app.recent_error_text().is_none());

        app.export_error = Some("bad output".to_owned());

        assert_eq!(app.recent_error_text().as_deref(), Some("bad output"));
    }
}
