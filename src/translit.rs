//! File-safe and Ren'Py-safe identifiers.
//!
//! The requested `transliterate` 0.1 crate is a string parser and does not
//! expose a transliteration function.  `deunicode` supplies the actual
//! Unicode -> ASCII mapping; no hand-written alphabet table is used here.

use std::collections::HashSet;
use std::path::Path;

use deunicode::deunicode;

use crate::model::{Asset, AssetKind, Project};

/// Transliterate arbitrary text and reduce it to lower_snake_case.
pub fn slugify(value: &str) -> String {
    let transliterated = deunicode(value);
    let mut slug = String::with_capacity(transliterated.len());
    let mut previous_was_separator = true;

    for ch in transliterated.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            previous_was_separator = false;
        } else if !slug.is_empty() && !previous_was_separator {
            slug.push('_');
            previous_was_separator = true;
        }
    }

    while slug.ends_with('_') {
        slug.pop();
    }
    slug
}

/// A valid Ren'Py/Python-ish identifier, or the supplied fallback.
pub fn identifier(value: &str, fallback: &str) -> String {
    let slug = slugify(value);
    match slug.as_bytes().first() {
        Some(first) if first.is_ascii_alphabetic() => slug,
        _ => fallback.to_owned(),
    }
}

/// Ren'Py variable name. Leading digits get a `v_` prefix instead of being dropped.
pub fn variable_identifier(value: &str) -> String {
    let slug = slugify(value);
    if slug.is_empty() {
        return "var".to_owned();
    }
    if slug.as_bytes()[0].is_ascii_alphabetic() {
        slug
    } else {
        format!("v_{slug}")
    }
}

pub fn character_identifier(id: &str, index: usize) -> String {
    identifier(id, &format!("char_{index}"))
}

pub fn screen_identifier(action: &str) -> String {
    identifier(action, "main_menu")
}

pub fn project_slug(name: &str) -> String {
    identifier(name, "renpy_modforge")
}

/// Asset names are derived from the asset index, never from a hand-written table.
pub fn asset_slug(name: &str, index: usize) -> String {
    identifier(name, &format!("asset_{index}"))
}

pub fn asset_extension(asset: &Asset) -> String {
    let extension = Path::new(&asset.path)
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| {
            value
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric())
                .map(|ch| ch.to_ascii_lowercase())
                .collect::<String>()
        })
        .filter(|value| !value.is_empty());

    extension.unwrap_or_else(|| match asset.kind {
        AssetKind::Background | AssetKind::Sprite => "png".to_owned(),
        AssetKind::Audio => "ogg".to_owned(),
        AssetKind::Font => "ttf".to_owned(),
    })
}

fn kind_dir(kind: &AssetKind) -> &'static str {
    match kind {
        AssetKind::Background | AssetKind::Sprite => "images",
        AssetKind::Audio => "audio",
        AssetKind::Font => "fonts",
    }
}

#[derive(Clone, Debug)]
pub struct PlannedAsset {
    #[allow(dead_code)] // Used by the exporter in stage 3.
    pub index: usize,
    pub original_name: String,
    pub kind: AssetKind,
    pub slug: String,
    pub path: String,
}

#[derive(Clone, Debug, Default)]
pub struct AssetPlan {
    pub assets: Vec<PlannedAsset>,
}

impl AssetPlan {
    pub fn build(project: &Project) -> Self {
        let mut allocator = NameAllocator::default();
        let mut assets = Vec::with_capacity(project.assets.len());

        for (index, asset) in project.assets.iter().enumerate() {
            let base = asset_slug(&asset.name, index);
            let slug = allocator.unique(&base);
            let path = format!(
                "{}/{}.{}",
                kind_dir(&asset.kind),
                slug,
                asset_extension(asset)
            );
            assets.push(PlannedAsset {
                index,
                original_name: asset.name.clone(),
                kind: asset.kind.clone(),
                slug,
                path,
            });
        }

        Self { assets }
    }

    pub fn by_name(&self, name: &str) -> Option<&PlannedAsset> {
        self.assets
            .iter()
            .find(|asset| asset.original_name == name)
    }

    pub fn first_of_kind(&self, kind: &AssetKind) -> Option<&PlannedAsset> {
        self.assets.iter().find(|asset| &asset.kind == kind)
    }
}

#[derive(Default)]
struct NameAllocator {
    used: HashSet<String>,
}

impl NameAllocator {
    fn unique(&mut self, base: &str) -> String {
        let mut candidate = base.to_owned();
        let mut suffix = 2;
        while !self.used.insert(candidate.clone()) {
            candidate = format!("{base}_{suffix}");
            suffix += 1;
        }
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_cyrillic_without_a_local_table() {
        assert_eq!(slugify("Привет, мир!"), "privet_mir");
        let slug = slugify("Ёлка");
        assert!(!slug.is_empty());
        assert!(slug
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_'));
    }

    #[test]
    fn falls_back_when_no_latin_letters_remain() {
        assert_eq!(asset_slug("!!!", 7), "asset_7");
        assert!(asset_slug("日本語", 3)
            .chars()
            .any(|ch| ch.is_ascii_alphabetic()));
    }

    #[test]
    fn variable_names_are_valid_identifiers() {
        assert_eq!(variable_identifier("score"), "score");
        assert_eq!(variable_identifier("123flag"), "v_123flag");
        assert_eq!(variable_identifier(""), "var");
    }

    #[test]
    fn asset_plan_normalizes_paths() {
        let project = Project {
            assets: vec![
                Asset {
                    name: "forest night".to_owned(),
                    kind: AssetKind::Background,
                    path: "images/forest.PNG".to_owned(),
                },
                Asset {
                    name: "forest night".to_owned(),
                    kind: AssetKind::Audio,
                    path: "audio/forest.ogg".to_owned(),
                },
            ],
            ..Default::default()
        };
        let plan = AssetPlan::build(&project);
        assert_eq!(plan.assets[0].slug, "forest_night");
        assert_eq!(plan.assets[0].path, "images/forest_night.png");
        assert_eq!(plan.assets[1].slug, "forest_night_2");
        assert_eq!(plan.assets[1].path, "audio/forest_night_2.ogg");
    }
}
