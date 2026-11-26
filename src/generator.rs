#![allow(dead_code)] // Public generation API is consumed by stages 2-3.

mod config_files;
mod screens;
mod script;

use crate::model::{AssetKind, Project};
use crate::translit::AssetPlan;

#[derive(Clone, Debug, Default)]
pub struct GeneratedFiles {
    pub script_rpy: String,
    pub screens_rpy: String,
    pub gui_rpy: String,
    pub options_rpy: String,
}

impl GeneratedFiles {
    pub fn files(&self) -> [(&'static str, &str); 4] {
        [
            ("script.rpy", &self.script_rpy),
            ("screens.rpy", &self.screens_rpy),
            ("gui.rpy", &self.gui_rpy),
            ("options.rpy", &self.options_rpy),
        ]
    }
}

pub fn generate(project: &Project) -> GeneratedFiles {
    let assets = AssetPlan::build(project);

    GeneratedFiles {
        script_rpy: script::generate(project, &assets),
        screens_rpy: screens::generate(project, &assets),
        gui_rpy: config_files::gui(project, &assets),
        options_rpy: config_files::options(project),
    }
}

pub(crate) fn project_name(project: &Project) -> &str {
    match project.name.trim() {
        "" => "RenPy ModForge Project",
        name => name,
    }
}

pub(crate) fn project_version(project: &Project) -> &str {
    match project.version.trim() {
        "" => "0.1.0",
        version => version,
    }
}

pub(crate) fn quote(value: &str) -> String {
    let mut result = String::with_capacity(value.len() + 2);
    result.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            '\n' => result.push_str("\\n"),
            '\r' => {}
            _ => result.push(ch),
        }
    }
    result.push('"');
    result
}

pub(crate) fn number(value: f32) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded - rounded.trunc()).abs() < 0.0001 {
        format!("{}", rounded as i64)
    } else {
        let text = format!("{rounded:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

pub(crate) fn hex_rgb(color: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

pub(crate) fn hex_rgba(color: [u8; 4]) -> String {
    format!(
        "#{:02x}{:02x}{:02x}{:02x}",
        color[0], color[1], color[2], color[3]
    )
}

pub(crate) fn contrast_text(background: [u8; 4], fallback: [u8; 4]) -> &'static str {
    if background[3] < 96 {
        return if luminance(fallback) > 0.58 {
            "#111318"
        } else {
            "#ffffff"
        };
    }
    if luminance(background) > 0.58 {
        "#111318"
    } else {
        "#ffffff"
    }
}

pub(crate) fn blend_color(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    [
        mix(a[0], b[0]),
        mix(a[1], b[1]),
        mix(a[2], b[2]),
        mix(a[3], b[3]),
    ]
}

pub(crate) fn font_path(assets: &AssetPlan) -> String {
    assets
        .first_of_kind(&AssetKind::Font)
        .map(|asset| asset.path.clone())
        .unwrap_or_else(|| "DejaVuSans.ttf".to_owned())
}

fn luminance(color: [u8; 4]) -> f32 {
    (0.299 * color[0] as f32 + 0.587 * color[1] as f32 + 0.114 * color[2] as f32) / 255.0
}

#[cfg(test)]
mod tests;
