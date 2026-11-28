use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use eframe::egui::Context;

use crate::editor::{Editor, EditorMode};
use crate::io;
use crate::packager;
use crate::renpy_import;

use super::App;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileAction {
    OpenProject,
    SaveProject,
    ImportRenpy,
    ExportZip,
    BuildGameExe,
    ExportTheme,
    ImportTheme,
}

pub(super) struct PendingDialog {
    pub action: FileAction,
    pub receiver: Receiver<Option<PathBuf>>,
}

impl App {
    pub(super) fn poll_dialog(&mut self, ctx: &Context) {
        let Some(pending) = self.pending_dialog.take() else {
            return;
        };

        match pending.receiver.try_recv() {
            Ok(Some(path)) => {
                self.handle_file_action(pending.action, path, ctx);
            }
            Ok(None) => {
                self.editor.status = Some("Диалог отменён".to_owned());
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.pending_dialog = Some(pending);
                ctx.request_repaint_after(Duration::from_millis(120));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.error = Some("Системный диалог завершился неожиданно".to_owned());
            }
        }
    }

    pub(super) fn start_dialog(&mut self, ctx: &Context, action: FileAction) {
        if self.pending_dialog.is_some() || self.editor.is_importing() {
            self.editor.status = Some("Дождитесь закрытия текущего диалога".to_owned());
            return;
        }
        let receiver = match action {
            FileAction::OpenProject => io::spawn_project_open(ctx.clone()),
            FileAction::SaveProject => io::spawn_project_save(ctx.clone()),
            FileAction::ImportRenpy => io::spawn_renpy_folder(ctx.clone()),
            FileAction::ExportZip => io::spawn_zip_save(ctx.clone()),
            FileAction::BuildGameExe => io::spawn_game_save(ctx.clone()),
            FileAction::ExportTheme => io::spawn_theme_save(ctx.clone()),
            FileAction::ImportTheme => io::spawn_theme_open(ctx.clone()),
        };
        self.pending_dialog = Some(PendingDialog { action, receiver });
        self.editor.status = Some("Выберите файл в системном диалоге…".to_owned());
    }

    fn handle_file_action(&mut self, action: FileAction, path: PathBuf, ctx: &Context) {
        match action {
            FileAction::OpenProject => self.open_project(&path),
            FileAction::SaveProject => self.save_project(&path),
            FileAction::ImportRenpy => self.import_renpy(&path),
            FileAction::ExportZip => self.export_zip(&path),
            FileAction::BuildGameExe => self.build_game_exe(&path),
            FileAction::ExportTheme => self.export_theme(&path),
            FileAction::ImportTheme => self.import_theme(&path, ctx),
        }
    }

    fn import_renpy(&mut self, path: &std::path::Path) {
        match renpy_import::import_project(path) {
            Ok((project, sources)) => {
                let steps = project.steps.len();
                let assets = project.assets.len();
                self.editor = Editor::from_project(project, sources);
                self.mode = EditorMode::Scene;
                self.player = None;
                self.audio.stop();
                self.error = None;
                self.editor.status = Some(format!(
                    "Ren'Py импортирован: {steps} шагов, {assets} ассетов"
                ));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn build_game_exe(&mut self, path: &std::path::Path) {
        match packager::build_game_exe(path, &self.editor.project, &self.editor.asset_sources) {
            Ok(report) => {
                self.error = None;
                self.editor.status = Some(format!(
                    "Игра собрана: {} ({:.1} МБ, {} ассетов)",
                    report.path.display(),
                    report.bytes as f64 / (1024.0 * 1024.0),
                    report.assets
                ));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn open_project(&mut self, path: &std::path::Path) {
        match io::load_project(path) {
            Ok((project, sources)) => {
                self.editor = Editor::from_project(project, sources);
                self.mode = EditorMode::Scene;
                self.player = None;
                self.audio.stop();
                self.error = None;
                self.editor.status = Some(format!("Проект загружен: {}", path.display()));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn save_project(&mut self, path: &std::path::Path) {
        let path = io::ensure_extension(path, "modforge");
        let mut project = self.editor.project.clone();
        project.theme = self.theme.clone();
        match io::save_project(&path, &project, &self.editor.asset_sources) {
            Ok(report) => {
                self.editor.project.theme = project.theme;
                self.editor.status = Some(format!(
                    "Сохранено: {} · ассетов скопировано {}, пропущено {}",
                    path.display(),
                    report.copied_assets,
                    report.skipped_assets
                ));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn export_zip(&mut self, path: &std::path::Path) {
        let path = io::ensure_extension(path, "zip");
        let mut project = self.editor.project.clone();
        project.theme = self.theme.clone();
        match io::export_zip(&path, &project, &self.editor.asset_sources) {
            Ok(report) => {
                self.editor.status = Some(format!(
                    "ZIP готов: {} · ассетов {}, пропущено {}",
                    path.display(),
                    report.written_assets,
                    report.skipped_assets
                ));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn export_theme(&mut self, path: &std::path::Path) {
        let path = io::ensure_extension(path, "json");
        match io::save_theme(&path, &self.theme) {
            Ok(()) => {
                self.editor.status = Some(format!("Тема экспортирована: {}", path.display()));
            }
            Err(err) => self.error = Some(err),
        }
    }

    fn import_theme(&mut self, path: &std::path::Path, ctx: &Context) {
        match io::load_theme(path) {
            Ok(theme) => {
                self.theme = theme;
                self.theme_dirty_at = None;
                self.theme.apply(ctx);
                if let Err(err) = self.theme.save_to_disk() {
                    log::warn!("could not save imported theme: {err}");
                }
                self.editor.status = Some(format!("Тема импортирована: {}", path.display()));
            }
            Err(err) => self.error = Some(err),
        }
    }
}
