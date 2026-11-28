//! Native file dialogs and project/asset serialization.
//!
//! All dialogs use `rfd::AsyncFileDialog` and one executor strategy:
//! a worker thread blocks on the future with `pollster`, sends the result
//! through an `mpsc` channel and wakes egui with `request_repaint`.

use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use eframe::egui::Context;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::generator;
use crate::model::{AssetKind, Project};
use crate::theme::AppTheme;
use crate::translit::AssetPlan;

#[derive(Clone)]
enum DialogKind {
    Asset(AssetKind),
    ProjectOpen,
    ProjectSave,
    ZipSave,
    GameSave,
    ThemeOpen,
    ThemeSave,
    RenpyFolder,
}

pub fn spawn_asset_picker(kind: AssetKind, ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::Asset(kind))
}

pub fn spawn_project_open(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::ProjectOpen)
}

pub fn spawn_project_save(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::ProjectSave)
}

pub fn spawn_zip_save(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::ZipSave)
}

pub fn spawn_game_save(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::GameSave)
}

pub fn spawn_theme_open(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::ThemeOpen)
}

pub fn spawn_theme_save(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::ThemeSave)
}

pub fn spawn_renpy_folder(ctx: Context) -> Receiver<Option<PathBuf>> {
    spawn_path_dialog(ctx, DialogKind::RenpyFolder)
}

fn spawn_path_dialog(ctx: Context, kind: DialogKind) -> Receiver<Option<PathBuf>> {
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        let (dialog, saving, folder) = match kind {
            DialogKind::Asset(kind) => {
                let dialog = match kind {
                    AssetKind::Background | AssetKind::Sprite => rfd::AsyncFileDialog::new()
                        .set_title("Импорт изображения")
                        .add_filter("Изображения", &["png", "jpg", "jpeg", "webp"]),
                    AssetKind::Audio => rfd::AsyncFileDialog::new()
                        .set_title("Импорт аудио")
                        .add_filter("Аудио", &["ogg", "mp3", "wav", "flac"]),
                    AssetKind::Font => rfd::AsyncFileDialog::new()
                        .set_title("Импорт шрифта")
                        .add_filter("Шрифты", &["ttf", "otf"]),
                };
                (dialog, false, false)
            }
            DialogKind::ProjectOpen => (
                rfd::AsyncFileDialog::new()
                    .set_title("Открыть проект RenPy ModForge")
                    .add_filter("RenPy ModForge", &["modforge"]),
                false,
                false,
            ),
            DialogKind::ProjectSave => (
                rfd::AsyncFileDialog::new()
                    .set_title("Сохранить проект RenPy ModForge")
                    .set_file_name("project.modforge")
                    .add_filter("RenPy ModForge", &["modforge"]),
                true,
                false,
            ),
            DialogKind::ZipSave => (
                rfd::AsyncFileDialog::new()
                    .set_title("Экспорт мода в ZIP")
                    .set_file_name("mod.zip")
                    .add_filter("ZIP", &["zip"]),
                true,
                false,
            ),
            DialogKind::GameSave => (
                rfd::AsyncFileDialog::new()
                    .set_title("Собрать игру в .exe")
                    .set_file_name("RenPyGame.exe")
                    .add_filter("Windows executable", &["exe"]),
                true,
                false,
            ),
            DialogKind::ThemeOpen => (
                rfd::AsyncFileDialog::new()
                    .set_title("Импорт темы")
                    .add_filter("JSON", &["json"]),
                false,
                false,
            ),
            DialogKind::ThemeSave => (
                rfd::AsyncFileDialog::new()
                    .set_title("Экспорт темы")
                    .set_file_name("theme.json")
                    .add_filter("JSON", &["json"]),
                true,
                false,
            ),
            DialogKind::RenpyFolder => (
                rfd::AsyncFileDialog::new().set_title("Выберите папку Ren'Py проекта (с game/)"),
                false,
                true,
            ),
        };

        let result = if saving {
            pollster::block_on(dialog.save_file())
        } else if folder {
            pollster::block_on(dialog.pick_folder())
        } else {
            pollster::block_on(dialog.pick_file())
        }
        .map(|file| file.path().to_path_buf());

        let _ = sender.send(result);
        ctx.request_repaint();
    });

    receiver
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SaveReport {
    pub copied_assets: usize,
    pub skipped_assets: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ZipReport {
    pub written_assets: usize,
    pub skipped_assets: usize,
}

pub fn ensure_extension(path: &Path, extension: &str) -> PathBuf {
    match path.extension().and_then(|value| value.to_str()) {
        Some(value) if value.eq_ignore_ascii_case(extension) => path.to_path_buf(),
        _ => path.with_extension(extension),
    }
}

pub fn save_project(
    path: &Path,
    project: &Project,
    sources: &[Option<PathBuf>],
) -> Result<SaveReport, String> {
    let mut report = SaveReport::default();
    let sidecar = sidecar_dir(path);

    for (index, asset) in project.assets.iter().enumerate() {
        let Some(relative) = safe_relative(&asset.path) else {
            report.skipped_assets += 1;
            continue;
        };
        let Some(source) = sources.get(index).and_then(|value| value.as_ref()) else {
            report.skipped_assets += 1;
            continue;
        };
        if !source.is_file() {
            report.skipped_assets += 1;
            continue;
        }

        let destination = sidecar.join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("Не удалось создать папку для ассетов: {err}"))?;
        }
        if same_file(source, &destination) {
            report.copied_assets += 1;
            continue;
        }
        fs::copy(source, &destination)
            .map_err(|err| format!("Не удалось скопировать {}: {err}", source.display()))?;
        report.copied_assets += 1;
    }

    let json = serde_json::to_string_pretty(project)
        .map_err(|err| format!("Не удалось сериализовать проект: {err}"))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("Не удалось создать папку проекта: {err}"))?;
        }
    }
    fs::write(path, json)
        .map_err(|err| format!("Не удалось записать {}: {err}", path.display()))?;
    Ok(report)
}

pub fn load_project(path: &Path) -> Result<(Project, Vec<Option<PathBuf>>), String> {
    let raw = fs::read_to_string(path)
        .map_err(|err| format!("Не удалось прочитать {}: {err}", path.display()))?;
    let project: Project = serde_json::from_str(&raw)
        .map_err(|err| format!("Файл .modforge повреждён или имеет неверный формат:\n{err}"))?;

    let sidecar = sidecar_dir(path);
    let sources = project
        .assets
        .iter()
        .map(|asset| {
            let relative = safe_relative(&asset.path)?;
            let candidate = sidecar.join(relative);
            candidate.is_file().then_some(candidate)
        })
        .collect::<Vec<_>>();

    Ok((project, sources))
}

pub fn save_theme(path: &Path, theme: &AppTheme) -> Result<(), String> {
    let json = serde_json::to_string_pretty(theme)
        .map_err(|err| format!("Не удалось сериализовать тему: {err}"))?;
    fs::write(path, json).map_err(|err| format!("Не удалось записать тему: {err}"))
}

pub fn load_theme(path: &Path) -> Result<AppTheme, String> {
    let raw =
        fs::read_to_string(path).map_err(|err| format!("Не удалось прочитать тему: {err}"))?;
    serde_json::from_str(&raw).map_err(|err| format!("Файл темы повреждён: {err}"))
}

pub fn export_zip(
    path: &Path,
    project: &Project,
    sources: &[Option<PathBuf>],
) -> Result<ZipReport, String> {
    let generated = generator::generate(project);
    let file = File::create(path).map_err(|err| format!("Не удалось создать ZIP: {err}"))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    for (name, contents) in generated.files() {
        writer
            .start_file(format!("game/{name}"), options)
            .map_err(|err| format!("Не удалось записать {name}: {err}"))?;
        io::Write::write_all(&mut writer, contents.as_bytes())
            .map_err(|err| format!("Не удалось записать {name}: {err}"))?;
    }

    let plan = AssetPlan::build(project);
    let mut report = ZipReport::default();
    for asset in &plan.assets {
        let Some(source) = sources.get(asset.index).and_then(|value| value.as_ref()) else {
            report.skipped_assets += 1;
            continue;
        };
        if !source.is_file() {
            report.skipped_assets += 1;
            continue;
        }

        let entry = format!("game/{}", asset.path);
        writer
            .start_file(entry.clone(), options)
            .map_err(|err| format!("Не удалось записать {entry}: {err}"))?;
        let mut input = BufReader::new(
            File::open(source)
                .map_err(|err| format!("Не удалось открыть {}: {err}", source.display()))?,
        );
        io::copy(&mut input, &mut writer)
            .map_err(|err| format!("Не удалось скопировать {entry}: {err}"))?;
        report.written_assets += 1;
    }

    writer
        .finish()
        .map_err(|err| format!("Не удалось завершить ZIP: {err}"))?;
    Ok(report)
}

fn sidecar_dir(project_path: &Path) -> PathBuf {
    let stem = project_path
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("project");
    project_path.with_file_name(format!("{stem}_assets"))
}

fn safe_relative(raw: &str) -> Option<PathBuf> {
    if raw.trim().is_empty() {
        return None;
    }
    let path = Path::new(raw);
    if path.is_absolute() {
        return None;
    }
    for component in path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => return None,
        }
    }
    Some(path.to_path_buf())
}

fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_directory_paths() {
        assert!(safe_relative("../secret").is_none());
        assert!(safe_relative("images/../../secret").is_none());
        assert!(safe_relative("images/bg.png").is_some());
    }

    #[test]
    fn ensures_expected_extension() {
        assert_eq!(
            ensure_extension(Path::new("mod"), "zip"),
            PathBuf::from("mod.zip")
        );
        assert_eq!(
            ensure_extension(Path::new("mod.ZIP"), "zip"),
            PathBuf::from("mod.ZIP")
        );
    }

    #[test]
    fn project_sidecar_and_zip_roundtrip() {
        let base = std::env::current_exe()
            .expect("test exe path")
            .parent()
            .expect("test exe directory")
            .join(format!("modforge_io_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("test work dir");
        let source = base.join("source.png");
        fs::write(&source, b"fake image bytes").expect("source asset");
        let project = Project {
            name: "IO test".to_owned(),
            assets: vec![crate::model::Asset {
                name: "bg".to_owned(),
                kind: AssetKind::Background,
                path: "images/bg.png".to_owned(),
            }],
            ..Default::default()
        };
        let project_path = base.join("demo.modforge");
        let report = save_project(&project_path, &project, &[Some(source)]).expect("save project");
        assert_eq!(report.copied_assets, 1);
        assert!(project_path.is_file());
        assert!(base.join("demo_assets/images/bg.png").is_file());

        let (loaded, sources) = load_project(&project_path).expect("load project");
        assert_eq!(loaded.assets.len(), 1);
        assert!(sources[0].is_some());

        let zip_path = base.join("demo.zip");
        let report = export_zip(&zip_path, &loaded, &sources).expect("export zip");
        assert_eq!(report.written_assets, 1);
        let zip_file = File::open(&zip_path).expect("zip open");
        let mut archive = zip::ZipArchive::new(zip_file).expect("zip archive");
        let mut names = Vec::new();
        for index in 0..archive.len() {
            names.push(
                archive
                    .by_index(index)
                    .expect("zip entry")
                    .name()
                    .to_owned(),
            );
        }
        assert!(names.contains(&"game/script.rpy".to_owned()));
        assert!(names.contains(&"game/screens.rpy".to_owned()));
        assert!(names.contains(&"game/gui.rpy".to_owned()));
        assert!(names.contains(&"game/options.rpy".to_owned()));
        assert!(names.contains(&"game/images/bg.png".to_owned()));
        assert!(!names.iter().any(|name| name.ends_with(".modforge")));

        let _ = fs::remove_dir_all(&base);
    }
}
