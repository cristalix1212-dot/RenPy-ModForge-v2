//! Single-file game packaging.
//!
//! A packaged game is the normal RenPy ModForge executable with a ZIP archive
//! appended to it:
//!
//! `[renpy-modforge.exe][game zip][MAGIC][offset u64][length u64]`
//!
//! On startup the executable detects the footer, extracts the archive to a
//! temporary directory and opens the built-in player directly.

use std::fs;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::model::Project;

const MAGIC: &[u8; 8] = b"MFGAME01";
const FOOTER_LEN: u64 = 24;

#[derive(Debug)]
pub struct BuildReport {
    pub path: PathBuf,
    pub bytes: u64,
    pub assets: usize,
    pub steps: usize,
}

/// Package the currently running editor executable with the given project.
pub fn build_game_exe(
    destination: &Path,
    project: &Project,
    sources: &[Option<PathBuf>],
) -> Result<BuildReport, String> {
    let current =
        std::env::current_exe().map_err(|err| format!("Не удалось найти текущий .exe: {err}"))?;
    if same_path(&current, destination) {
        return Err("Нельзя перезаписать сам исполняемый файл. Выберите другое имя.".to_owned());
    }

    let (zip, assets) = build_zip(project, sources)?;
    fs::copy(&current, destination)
        .map_err(|err| format!("Не удалось скопировать движок: {err}"))?;

    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(destination)
        .map_err(|err| format!("Не удалось открыть {}: {err}", destination.display()))?;
    let offset = file
        .seek(SeekFrom::End(0))
        .map_err(|err| format!("Не удалось определить размер .exe: {err}"))?;
    file.write_all(&zip)
        .map_err(|err| format!("Не удалось записать данные игры: {err}"))?;
    file.write_all(MAGIC)
        .map_err(|err| format!("Не удалось записать подпись игры: {err}"))?;
    file.write_all(&offset.to_le_bytes())
        .map_err(|err| format!("Не удалось записать смещение: {err}"))?;
    file.write_all(&(zip.len() as u64).to_le_bytes())
        .map_err(|err| format!("Не удалось записать длину: {err}"))?;
    file.flush().ok();

    let bytes = fs::metadata(destination)
        .map(|meta| meta.len())
        .unwrap_or(0);
    Ok(BuildReport {
        path: destination.to_path_buf(),
        bytes,
        assets,
        steps: project.steps.len(),
    })
}

/// Build directly from a `.modforge` file or a Ren'Py project folder.
pub fn build_from_path(source: &Path, destination: &Path) -> Result<BuildReport, String> {
    let (project, sources) = if source.is_dir() {
        crate::renpy_import::import_project(source)?
    } else {
        crate::io::load_project(source)?
    };
    build_game_exe(destination, &project, &sources)
}

/// If the current executable has an appended game, extract it and load it.
pub fn load_embedded_project() -> Option<(Project, Vec<Option<PathBuf>>, PathBuf)> {
    boot_log("load: start");
    let bytes = match read_embedded_zip() {
        Some(bytes) => {
            boot_log(&format!("load: zip bytes={}", bytes.len()));
            bytes
        }
        None => {
            boot_log("load: no footer");
            return None;
        }
    };
    let Some(dir) = prepare_game_dir() else {
        boot_log("load: no writable temp dir");
        return None;
    };
    boot_log(&format!("load: temp={}", dir.display()));
    if let Err(err) = extract_zip(&bytes, &dir) {
        boot_log(&format!("load: extract failed: {err}"));
        return None;
    }
    let project_path = dir.join("game.modforge");
    let (project, sources) = match crate::io::load_project(&project_path) {
        Ok(value) => value,
        Err(err) => {
            boot_log(&format!("load: project failed: {err}"));
            return None;
        }
    };
    boot_log(&format!("load: ok steps={}", project.steps.len()));
    Some((project, sources, dir))
}

fn boot_log(message: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(parent) = exe.parent() else {
        return;
    };
    let path = parent.join("modforge_boot.log");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{message}");
    }
}

fn prepare_game_dir() -> Option<PathBuf> {
    let pid = std::process::id();
    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local)
                .join("RenPyModForge")
                .join("running")
                .join(format!("game_{pid}")),
        );
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join(format!(".modforge_game_{pid}")));
        }
    }
    candidates.push(
        std::env::temp_dir()
            .join("RenPyModForge")
            .join(format!("game_{pid}")),
    );

    for dir in candidates {
        let _ = fs::remove_dir_all(&dir);
        if fs::create_dir_all(&dir).is_ok() {
            return Some(dir);
        }
    }
    None
}

fn build_zip(project: &Project, sources: &[Option<PathBuf>]) -> Result<(Vec<u8>, usize), String> {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(&mut cursor);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    writer
        .start_file("game.modforge", options)
        .map_err(|err| format!("ZIP: {err}"))?;
    let json = serde_json::to_vec_pretty(project)
        .map_err(|err| format!("Не удалось сериализовать проект: {err}"))?;
    writer
        .write_all(&json)
        .map_err(|err| format!("ZIP: {err}"))?;

    let mut assets = 0;
    for (index, asset) in project.assets.iter().enumerate() {
        let Some(Some(source)) = sources.get(index) else {
            continue;
        };
        let Ok(data) = fs::read(source) else {
            continue;
        };
        let name = format!("game_assets/{}", asset.path.replace('\\', "/"));
        writer
            .start_file(name, options)
            .map_err(|err| format!("ZIP: {err}"))?;
        writer
            .write_all(&data)
            .map_err(|err| format!("ZIP: {err}"))?;
        assets += 1;
    }

    writer.finish().map_err(|err| format!("ZIP: {err}"))?;
    Ok((cursor.into_inner(), assets))
}

fn read_embedded_zip() -> Option<Vec<u8>> {
    let path = std::env::current_exe().ok()?;
    let mut file = fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    if size < FOOTER_LEN {
        return None;
    }
    file.seek(SeekFrom::Start(size - FOOTER_LEN)).ok()?;
    let mut footer = [0u8; 24];
    file.read_exact(&mut footer).ok()?;
    if &footer[0..8] != MAGIC {
        return None;
    }
    let offset = u64::from_le_bytes(footer[8..16].try_into().ok()?);
    let length = u64::from_le_bytes(footer[16..24].try_into().ok()?);
    if offset > size || length > size || offset + length > size - FOOTER_LEN {
        return None;
    }
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut data = vec![0u8; length as usize];
    file.read_exact(&mut data).ok()?;
    Some(data)
}

fn extract_zip(bytes: &[u8], destination: &Path) -> Result<(), String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|err| format!("Повреждён архив игры: {err}"))?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("Архив игры: {err}"))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let path = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&path).map_err(|err| format!("{}: {err}", path.display()))?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
        }
        let mut output =
            fs::File::create(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|err| format!("{}: {err}", path.display()))?;
    }
    Ok(())
}

fn same_path(a: &Path, b: &Path) -> bool {
    let Ok(a) = fs::canonicalize(a) else {
        return false;
    };
    let Ok(b) = fs::canonicalize(b) else {
        return false;
    };
    a == b
}
