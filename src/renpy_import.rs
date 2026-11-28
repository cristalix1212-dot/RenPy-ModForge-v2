//! Import a plain Ren'Py project into the editable RenPy ModForge model.
//!
//! Supported: `script.rpy` statements produced by this editor plus common
//! Ren'Py statements, image/audio definitions, Character definitions,
//! `options.rpy` project name/version and `gui.rpy` font. Unsupported lines
//! inside `label start` are preserved as `Step::Raw`.

mod parser;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Asset, AssetKind, Character, MenuButton, Project, Step};
use crate::theme::AppTheme;
use crate::translit::AssetPlan;

#[derive(Clone, Debug)]
pub(crate) struct Def {
    pub name: String,
    pub path: String,
}

pub fn import_project(path: &Path) -> Result<(Project, Vec<Option<PathBuf>>), String> {
    let game_dir = find_game_dir(path)?;
    let mut files = Vec::new();
    collect_rpy(&game_dir, 0, &mut files);
    if files.is_empty() {
        return Err("В выбранной папке не найдено .rpy-файлов".to_owned());
    }
    files.sort();

    let mut all_lines = Vec::new();
    for file in &files {
        let content = fs::read_to_string(file)
            .map_err(|err| format!("Не удалось прочитать {}: {err}", file.display()))?;
        all_lines.extend(content.lines().map(str::to_owned));
    }

    let mut project = Project {
        name: "Импортированный проект".to_owned(),
        version: "0.1.0".to_owned(),
        theme: AppTheme::default(),
        ..Default::default()
    };
    parse_meta(&all_lines, &mut project);
    parse_gui(&all_lines, &mut project);

    let mut image_defs = parse_image_defs(&all_lines);
    for def in scan_images(&game_dir) {
        if !image_defs.iter().any(|existing| existing.name == def.name) {
            image_defs.push(def);
        }
    }
    let mut audio_defs = parse_audio_defs(&all_lines);
    let usage = collect_usage(&all_lines);
    let scene_names = collect_scene_names(&all_lines, &image_defs);
    let font_def = parse_font(&all_lines).or_else(|| find_font(&game_dir));

    // Audio files referenced directly by `play music "..."`.
    for path in &usage.music_paths {
        if !audio_defs.iter().any(|def| def.path == *path) {
            audio_defs.push(Def {
                name: path
                    .rsplit('/')
                    .next()
                    .unwrap_or("music")
                    .rsplit_once('.')
                    .map(|(stem, _)| stem.to_owned())
                    .unwrap_or_else(|| "music".to_owned()),
                path: path.clone(),
            });
        }
    }

    image_defs.sort_by(|a, b| a.name.cmp(&b.name));
    image_defs.dedup_by(|a, b| a.name == b.name);
    audio_defs.sort_by(|a, b| a.name.cmp(&b.name));
    audio_defs.dedup_by(|a, b| a.name == b.name);

    let mut sources = Vec::new();
    for def in &image_defs {
        let kind = if scene_names.contains(&def.name) {
            AssetKind::Background
        } else {
            AssetKind::Sprite
        };
        add_asset(&mut project, &game_dir, def, kind, &mut sources);
    }
    for def in &audio_defs {
        add_asset(&mut project, &game_dir, def, AssetKind::Audio, &mut sources);
    }
    if let Some(font) = &font_def {
        add_asset(&mut project, &game_dir, font, AssetKind::Font, &mut sources);
    }

    let plan = AssetPlan::build(&project);
    for (index, asset) in project.assets.iter_mut().enumerate() {
        if let Some(planned) = plan.assets.get(index) {
            asset.path = planned.path.clone();
        }
    }

    project.characters = parse_characters(&all_lines);
    for character in &mut project.characters {
        character.sprites = image_defs
            .iter()
            .filter(|def| {
                def.name.starts_with(&format!("{}_", character.id))
                    || def.name.starts_with(&format!("{} ", character.id))
            })
            .map(|def| def.name.clone())
            .collect();
    }

    project.steps = parser::parse_script(&all_lines, &image_defs, &audio_defs);
    if project.steps.is_empty() {
        project.steps.push(Step::Raw {
            code: "# RenPy ModForge: в script.rpy не найден label start".to_owned(),
        });
    }

    Ok((project, sources))
}

fn find_game_dir(path: &Path) -> Result<PathBuf, String> {
    let base = if path.is_file() {
        path.parent().unwrap_or(path).to_path_buf()
    } else {
        path.to_path_buf()
    };
    let candidates = [base.join("game"), base.clone()];
    for candidate in candidates {
        if candidate.is_dir()
            && fs::read_dir(&candidate)
                .ok()
                .map(|entries| {
                    entries.filter_map(Result::ok).any(|entry| {
                        entry.path().extension().and_then(|e| e.to_str()) == Some("rpy")
                    })
                })
                .unwrap_or(false)
        {
            return Ok(candidate);
        }
    }
    Err("Не найдена папка game/ с .rpy-файлами".to_owned())
}

fn collect_rpy(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rpy(&path, depth + 1, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rpy") {
            out.push(path);
        }
    }
}

fn parse_meta(lines: &[String], project: &mut Project) {
    for line in lines {
        let line = line.trim();
        if let Some(value) = string_after(line, "define config.name") {
            project.name = value;
        }
        if let Some(value) = string_after(line, "define config.version") {
            project.version = value;
        }
        if let Some(value) = string_after(line, "define gui.text_color") {
            if let Some(color) = parse_color(&value) {
                project.theme.text = color;
            }
        }
        if let Some(value) = string_after(line, "define gui.accent_color") {
            if let Some(color) = parse_color(&value) {
                project.theme.accent = color;
            }
        }
        if let Some(value) = string_after(line, "define gui.muted_color") {
            if let Some(color) = parse_color(&value) {
                project.theme.text_muted = color;
            }
        }
    }
}

fn parse_gui(lines: &[String], project: &mut Project) {
    let mut found_quick = false;

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed == "style say_window is window:" {
            for prop in block_lines(lines, index + 1) {
                if let Some(value) = number_prop(prop, "xpos") {
                    project.gui.say_window.x = value;
                } else if let Some(value) = number_prop(prop, "ypos") {
                    project.gui.say_window.y = value;
                } else if let Some(value) = number_prop(prop, "xsize") {
                    project.gui.say_window.w = value;
                } else if let Some(value) = number_prop(prop, "ysize") {
                    project.gui.say_window.h = value;
                } else if let Some(value) = solid_color(prop) {
                    project.gui.say_window.color = value;
                }
            }
        } else if trimmed == "style say_dialogue is text:" {
            for prop in block_lines(lines, index + 1) {
                if let Some(value) = number_prop(prop, "size") {
                    project.gui.say_window.font_size = value;
                } else if let Some(value) = color_prop(prop, "color") {
                    project.gui.say_window.text_color = value;
                }
            }
        } else if trimmed == "screen main_menu():" {
            let end = block_end(lines, index + 1);
            let mut cursor = index + 1;
            while cursor < end {
                let text = lines[cursor].trim();
                if let Some(label) = textbutton_label(text) {
                    let mut button = MenuButton {
                        label,
                        action: "Start".to_owned(),
                        x: 760.0,
                        y: 430.0,
                        w: 400.0,
                        h: 54.0,
                        color: project.theme.button_bg,
                    };
                    let mut prop_index = cursor + 1;
                    while prop_index < end
                        && indent_of(&lines[prop_index]) > indent_of(&lines[cursor])
                    {
                        let prop = lines[prop_index].trim();
                        if let Some(value) = number_prop(prop, "xpos") {
                            button.x = value;
                        } else if let Some(value) = number_prop(prop, "ypos") {
                            button.y = value;
                        } else if let Some(value) = number_prop(prop, "xsize") {
                            button.w = value;
                        } else if let Some(value) = number_prop(prop, "ysize") {
                            button.h = value;
                        } else if let Some(value) = solid_color(prop) {
                            button.color = value;
                        } else if let Some(action) = prop.strip_prefix("action ") {
                            button.action = map_action(action.trim());
                        }
                        prop_index += 1;
                    }
                    project.gui.main_menu_buttons.push(button);
                    cursor = prop_index;
                    continue;
                }
                cursor += 1;
            }
        } else if trimmed == "screen quick_menu():" {
            found_quick = true;
            for prop in block_lines(lines, index + 1) {
                if let Some(value) = number_prop(prop, "xpos") {
                    project.gui.quick_menu.x = value;
                } else if let Some(value) = number_prop(prop, "ypos") {
                    project.gui.quick_menu.y = value;
                }
            }
        }
    }

    if lines.iter().any(|line| line.contains("screen quick_menu")) {
        project.gui.quick_menu.enabled = found_quick;
    }
}

fn block_lines<'a>(lines: &'a [String], start: usize) -> impl Iterator<Item = &'a str> {
    let base = lines.get(start).map(|line| indent_of(line)).unwrap_or(0);
    lines[start..]
        .iter()
        .take_while(move |line| indent_of(line) >= base)
        .map(|line| line.trim())
}

fn block_end(lines: &[String], start: usize) -> usize {
    let base = lines.get(start).map(|line| indent_of(line)).unwrap_or(0);
    lines[start..]
        .iter()
        .position(|line| indent_of(line) < base)
        .map(|offset| start + offset)
        .unwrap_or(lines.len())
}

fn number_prop(line: &str, key: &str) -> Option<f32> {
    let rest = line.strip_prefix(key)?.trim_start();
    let end = rest
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-'))
        .unwrap_or(rest.len());
    rest[..end].parse::<f32>().ok()
}

fn solid_color(line: &str) -> Option<[u8; 4]> {
    let rest = line.strip_prefix("background Solid(")?;
    parse_color(&quoted(rest)?)
}

fn color_prop(line: &str, key: &str) -> Option<[u8; 4]> {
    let rest = line.strip_prefix(key)?;
    parse_color(&quoted(rest)?)
}

fn textbutton_label(line: &str) -> Option<String> {
    let rest = line.strip_prefix("textbutton ")?;
    if !rest.ends_with(':') {
        return None;
    }
    quoted(rest)
}

fn map_action(action: &str) -> String {
    if action.starts_with("Start(") {
        "Start".to_owned()
    } else if action.contains("ShowMenu(\"load\")") {
        "Load".to_owned()
    } else if action.contains("ShowMenu(\"preferences\")") {
        "Prefs".to_owned()
    } else if action.starts_with("Quit(") {
        "Quit".to_owned()
    } else if let Some(rest) = action.strip_prefix("ShowMenu(") {
        quoted(rest).unwrap_or_else(|| "Start".to_owned())
    } else {
        action.to_owned()
    }
}

fn indent_of(line: &str) -> usize {
    line.chars().take_while(|ch| *ch == ' ').count()
}

fn parse_color(raw: &str) -> Option<[u8; 4]> {
    let hex = raw.trim_start_matches('#');
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    let a = if hex.len() == 8 {
        u8::from_str_radix(&hex[6..8], 16).unwrap_or(255)
    } else {
        255
    };
    Some([r, g, b, a])
}

fn parse_image_defs(lines: &[String]) -> Vec<Def> {
    let mut defs = Vec::new();
    for line in lines {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("image ") else {
            continue;
        };
        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };
        if let Some(path) = quoted(value) {
            defs.push(Def {
                name: name.trim().to_owned(),
                path,
            });
        }
    }
    defs
}

fn parse_audio_defs(lines: &[String]) -> Vec<Def> {
    let mut defs = Vec::new();
    for line in lines {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("define audio.") else {
            continue;
        };
        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };
        if let Some(path) = quoted(value) {
            defs.push(Def {
                name: name.trim().to_owned(),
                path,
            });
        }
    }
    defs
}

fn parse_font(lines: &[String]) -> Option<Def> {
    for line in lines {
        if let Some(value) = string_after(line.trim(), "define gui.text_font") {
            return Some(Def {
                name: "font".to_owned(),
                path: value,
            });
        }
    }
    None
}

fn scan_images(game_dir: &Path) -> Vec<Def> {
    let mut defs = Vec::new();
    collect_media(
        &game_dir.join("images"),
        game_dir,
        &["png", "jpg", "jpeg", "webp"],
        &mut defs,
    );
    defs
}

fn find_font(game_dir: &Path) -> Option<Def> {
    let mut defs = Vec::new();
    collect_media(game_dir, game_dir, &["ttf", "otf"], &mut defs);
    defs.into_iter().next()
}

fn collect_media(dir: &Path, root: &Path, extensions: &[&str], out: &mut Vec<Def>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_media(&path, root, extensions, out);
            continue;
        }
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            continue;
        };
        if !extensions
            .iter()
            .any(|wanted| wanted.eq_ignore_ascii_case(extension))
        {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        out.push(Def {
            name: name.to_owned(),
            path: relative,
        });
    }
}

fn add_asset(
    project: &mut Project,
    game_dir: &Path,
    def: &Def,
    kind: AssetKind,
    sources: &mut Vec<Option<PathBuf>>,
) {
    if project.assets.iter().any(|asset| asset.name == def.name) {
        return;
    }
    let source = game_dir.join(def.path.replace('/', "\\"));
    sources.push(source.is_file().then_some(source));
    project.assets.push(Asset {
        name: def.name.clone(),
        kind,
        path: def.path.clone(),
    });
}

fn parse_characters(lines: &[String]) -> Vec<Character> {
    let mut characters = Vec::new();
    for line in lines {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("define ") else {
            continue;
        };
        let Some((var, value)) = rest.split_once('=') else {
            continue;
        };
        let value = value.trim();
        if !value.starts_with("Character(") {
            continue;
        }
        let id = var.trim().to_owned();
        if id.is_empty() {
            continue;
        }
        let name = quoted(value).unwrap_or_else(|| id.clone());
        let color = value
            .split_once("color=")
            .and_then(|(_, rest)| quoted(rest))
            .and_then(|hex| parse_hex_color(&hex))
            .unwrap_or([235, 240, 248, 255]);
        characters.push(Character {
            id,
            name,
            color,
            sprites: Vec::new(),
        });
    }
    characters
}

struct Usage {
    music_paths: Vec<String>,
}

fn collect_usage(lines: &[String]) -> Usage {
    let mut music_paths = Vec::new();
    for line in lines {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("play music ") {
            if let Some(path) = quoted(rest) {
                music_paths.push(path);
            }
        }
    }
    Usage { music_paths }
}

fn collect_scene_names(lines: &[String], image_defs: &[Def]) -> HashSet<String> {
    let mut names = HashSet::new();
    for line in lines {
        let Some(rest) = line.trim().strip_prefix("scene ") else {
            continue;
        };
        for def in image_defs {
            if rest == def.name
                || rest
                    .strip_prefix(&def.name)
                    .map(|tail| tail.starts_with(' '))
                    .unwrap_or(false)
            {
                names.insert(def.name.clone());
            }
        }
    }
    names
}

fn string_after(line: &str, prefix: &str) -> Option<String> {
    line.strip_prefix(prefix)
        .and_then(|rest| rest.split_once('=').map(|(_, value)| value.trim()))
        .and_then(quoted)
}

fn quoted(value: &str) -> Option<String> {
    let start = value.find('"')? + 1;
    let mut escaped = false;
    let mut end = None;
    for (offset, ch) in value[start..].char_indices() {
        if ch == '"' && !escaped {
            end = Some(start + offset);
            break;
        }
        escaped = ch == '\\' && !escaped;
        if ch != '\\' {
            escaped = false;
        }
    }
    let end = end?;
    Some(
        value[start..end]
            .replace("\\n", "\n")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\"),
    )
}

fn parse_hex_color(raw: &str) -> Option<[u8; 4]> {
    let hex = raw.trim_start_matches('#');
    if hex.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b, 255])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_definitions() {
        let lines = vec![
            "define e = Character(\"Eileen\", color=\"#ffcc00\")".to_owned(),
            "image bg room = \"images/bg room.png\"".to_owned(),
            "define audio.theme = \"audio/theme.ogg\"".to_owned(),
        ];
        let chars = parse_characters(&lines);
        assert_eq!(chars[0].name, "Eileen");
        assert_eq!(chars[0].color, [255, 204, 0, 255]);
        let images = parse_image_defs(&lines);
        assert_eq!(images[0].name, "bg room");
        let audio = parse_audio_defs(&lines);
        assert_eq!(audio[0].name, "theme");
    }

    #[test]
    fn extracts_options() {
        let mut project = Project::default();
        parse_meta(
            &[
                "define config.name = _(\"Ночной лес\")".to_owned(),
                "define config.version = \"2.4\"".to_owned(),
            ],
            &mut project,
        );
        assert_eq!(project.name, "Ночной лес");
        assert_eq!(project.version, "2.4");
    }

    #[test]
    fn imports_a_small_renpy_project() {
        let base = std::env::current_exe()
            .expect("test exe")
            .parent()
            .expect("test dir")
            .join(format!("renpy_import_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let game = base.join("game");
        fs::create_dir_all(game.join("images")).expect("images");
        fs::create_dir_all(game.join("audio")).expect("audio");
        fs::create_dir_all(game.join("fonts")).expect("fonts");
        fs::write(game.join("images/bg room.png"), b"png").expect("bg");
        fs::write(game.join("images/eileen smile.png"), b"png").expect("sprite");
        fs::write(game.join("audio/theme.ogg"), b"ogg").expect("audio");
        fs::write(game.join("fonts/font.ttf"), b"ttf").expect("font");
        fs::write(
            game.join("options.rpy"),
            "define config.name = _(\"Test import\")\ndefine config.version = \"3.1\"\n",
        )
        .expect("options");
        fs::write(
            game.join("gui.rpy"),
            "define gui.text_font = \"fonts/font.ttf\"\n",
        )
        .expect("gui");
        fs::write(
            game.join("script.rpy"),
            "\
define e = Character(\"Eileen\", color=\"#ffcc00\")\n\
image bg room = \"images/bg room.png\"\n\
image eileen smile = \"images/eileen smile.png\"\n\
define audio.theme = \"audio/theme.ogg\"\n\
\n\
label start:\n\
    scene bg room with Dissolve(0.5)\n\
    show eileen smile at Transform(xpos=100, ypos=200, zoom=1.2) zorder 5\n\
    e \"Hello\"\n\
    play music \"audio/theme.ogg\"\n\
    stop music\n\
    return\n",
        )
        .expect("script");

        let (project, sources) = import_project(&base).expect("import");
        assert_eq!(project.name, "Test import");
        assert_eq!(project.version, "3.1");
        assert_eq!(project.characters.len(), 1);
        assert_eq!(project.assets.len(), 4);
        assert!(project
            .assets
            .iter()
            .any(|asset| asset.kind == AssetKind::Background));
        assert!(project
            .steps
            .iter()
            .any(|step| matches!(step, Step::StopMusic)));
        assert!(sources.iter().any(Option::is_some));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn example_project_uses_every_step_twice_and_roundtrips() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let (project, sources) =
            crate::io::load_project(&root.join("examples/test_novel.modforge"))
                .expect("load example");
        let mut counts = [0usize; 11];
        count_steps(&project.steps, &mut counts);
        assert!(
            counts.iter().all(|count| *count >= 2),
            "not every step type is used twice: {counts:?}"
        );
        assert!(project.assets.len() >= 7);
        assert_eq!(project.characters.len(), 2);

        let base = std::env::current_exe()
            .expect("test exe")
            .parent()
            .expect("test dir")
            .join(format!("renpy_roundtrip_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let game = base.join("game");
        fs::create_dir_all(&game).expect("game dir");
        let generated = crate::generator::generate(&project);
        for (name, contents) in generated.files() {
            fs::write(game.join(name), contents).expect("rpy file");
        }
        for (index, asset) in project.assets.iter().enumerate() {
            let Some(source) = sources.get(index).and_then(|value| value.as_ref()) else {
                continue;
            };
            let destination = game.join(&asset.path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).expect("asset dir");
            }
            fs::copy(source, destination).expect("asset copy");
        }

        let (imported, imported_sources) = import_project(&base).expect("roundtrip import");
        assert!(imported.steps.len() >= project.steps.len());
        assert_eq!(imported.characters.len(), project.characters.len());
        assert_eq!(imported.assets.len(), project.assets.len());
        assert!(
            imported_sources
                .iter()
                .filter(|source| source.is_some())
                .count()
                >= 7
        );
        assert!(imported
            .steps
            .iter()
            .any(|step| matches!(step, Step::StopMusic)));
        assert!(imported
            .steps
            .iter()
            .any(|step| matches!(step, Step::Music { .. })));
        assert_eq!(
            imported.gui.main_menu_buttons.len(),
            project.gui.main_menu_buttons.len()
        );
        assert_eq!(imported.gui.say_window.x, project.gui.say_window.x);
        assert!(imported.gui.quick_menu.enabled);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore = "writes a fixture for manual Ren'Py lint"]
    fn export_example_fixture() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let (project, sources) =
            crate::io::load_project(&root.join("examples/test_novel.modforge"))
                .expect("example project");
        let base = root.join("renpy-test");
        let _ = fs::remove_dir_all(&base);
        let game = base.join("game");
        fs::create_dir_all(&game).expect("game dir");
        for (name, contents) in crate::generator::generate(&project).files() {
            fs::write(game.join(name), contents).expect("rpy file");
        }
        for (index, asset) in project.assets.iter().enumerate() {
            let Some(source) = sources.get(index).and_then(|value| value.as_ref()) else {
                continue;
            };
            let destination = game.join(&asset.path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).expect("asset dir");
            }
            fs::copy(source, destination).expect("asset copy");
        }
    }

    fn count_steps(steps: &[Step], counts: &mut [usize; 11]) {
        for step in steps {
            let index = match step {
                Step::Background { .. } => 0,
                Step::Sprite { .. } => 1,
                Step::Say { .. } => 2,
                Step::Choice { .. } => 3,
                Step::Variable { .. } => 4,
                Step::Condition {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    count_steps(then_branch, counts);
                    count_steps(else_branch, counts);
                    5
                }
                Step::Random {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    count_steps(then_branch, counts);
                    count_steps(else_branch, counts);
                    6
                }
                Step::Screamer { .. } => 7,
                Step::Music { .. } => 8,
                Step::StopMusic => 9,
                Step::Raw { .. } => 10,
            };
            counts[index] += 1;
        }
    }
}
