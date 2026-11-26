use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use eframe::egui::{self, Context, TextureHandle, TextureOptions};

use crate::io;
use crate::model::{Asset, AssetKind, Character, MenuButton, Project};
use crate::theme::AppTheme;
use crate::translit::AssetPlan;

mod steps;

pub use steps::step_summary;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    Root,
    Then,
    Else,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StepSegment {
    pub index: usize,
    pub branch: Branch,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct StepPath(pub Vec<StepSegment>);

impl StepPath {
    pub fn root(index: usize) -> Self {
        Self(vec![StepSegment {
            index,
            branch: Branch::Root,
        }])
    }

    pub fn child(&self, branch: Branch, index: usize) -> Self {
        let mut segments = self.0.clone();
        segments.push(StepSegment { index, branch });
        Self(segments)
    }

    pub fn with_last_index(&self, index: usize) -> Self {
        let mut segments = self.0.clone();
        if let Some(last) = segments.last_mut() {
            last.index = index;
        }
        Self(segments)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    None,
    Step(StepPath),
    Character(usize),
    Asset(usize),
    MenuButton(usize),
    SayWindow,
    QuickMenu,
    ProjectSettings,
}

impl Default for Selection {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddTarget {
    Root,
    Then(StepPath),
    Else(StepPath),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorMode {
    Scene,
    MainMenu,
    Settings,
    DialogueWindow,
    Code,
}

impl EditorMode {
    pub const ALL: [Self; 5] = [
        Self::Scene,
        Self::MainMenu,
        Self::Settings,
        Self::DialogueWindow,
        Self::Code,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Scene => "Сцена",
            Self::MainMenu => "Главное меню",
            Self::Settings => "Настройки",
            Self::DialogueWindow => "Окно диалогов",
            Self::Code => "Код",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    Background,
    Sprite,
    Say,
    Choice,
    Variable,
    Condition,
    Random,
    Screamer,
    Music,
    StopMusic,
    Raw,
}

impl StepKind {
    pub const ALL: [Self; 11] = [
        Self::Background,
        Self::Sprite,
        Self::Say,
        Self::Choice,
        Self::Variable,
        Self::Condition,
        Self::Random,
        Self::Screamer,
        Self::Music,
        Self::StopMusic,
        Self::Raw,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Background => "Фон",
            Self::Sprite => "Спрайт",
            Self::Say => "Реплика",
            Self::Choice => "Выбор",
            Self::Variable => "Переменная",
            Self::Condition => "Условие",
            Self::Random => "Случайность",
            Self::Screamer => "Скример",
            Self::Music => "Музыка",
            Self::StopMusic => "Стоп музыка",
            Self::Raw => "Код Ren'Py",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeTab {
    Script,
    Screens,
    Gui,
    Options,
}

impl CodeTab {
    pub const ALL: [Self; 4] = [Self::Script, Self::Screens, Self::Gui, Self::Options];

    pub fn label(self) -> &'static str {
        match self {
            Self::Script => "script.rpy",
            Self::Screens => "screens.rpy",
            Self::Gui => "gui.rpy",
            Self::Options => "options.rpy",
        }
    }
}

pub struct Editor {
    pub project: Project,
    pub selection: Selection,
    pub asset_sources: Vec<Option<PathBuf>>,
    pub textures: HashMap<PathBuf, Option<TextureHandle>>,
    cover_texture: Option<TextureHandle>,
    pub import_rx: Option<Receiver<Option<PathBuf>>>,
    pub import_kind: Option<AssetKind>,
    pub pending_add: Option<AddTarget>,
    pub code_tab: CodeTab,
    pub status: Option<String>,
}

impl Editor {
    pub fn new(project: Project) -> Self {
        let asset_sources = vec![None; project.assets.len()];
        Self {
            project,
            selection: Selection::None,
            asset_sources,
            textures: HashMap::new(),
            cover_texture: None,
            import_rx: None,
            import_kind: None,
            pending_add: None,
            code_tab: CodeTab::Script,
            status: None,
        }
    }

    pub fn from_project(project: Project, sources: Vec<Option<PathBuf>>) -> Self {
        let mut editor = Self::new(project);
        if editor.asset_sources.len() == sources.len() {
            editor.asset_sources = sources;
        }
        editor
    }

    pub fn reset(&mut self, theme: AppTheme) {
        self.project = Project {
            name: "Новый проект".to_owned(),
            version: "0.1.0".to_owned(),
            theme,
            ..Default::default()
        };
        self.asset_sources.clear();
        self.textures.clear();
        self.import_rx = None;
        self.import_kind = None;
        self.selection = Selection::None;
        self.pending_add = None;
        self.status = None;
    }

    pub fn project_name(&self) -> &str {
        match self.project.name.trim() {
            "" => "Без имени",
            name => name,
        }
    }

    pub fn poll_import(&mut self, ctx: &Context) {
        let Some(receiver) = self.import_rx.as_ref() else {
            return;
        };
        let result = receiver.try_recv();
        match result {
            Ok(path) => {
                self.import_rx = None;
                let kind = self.import_kind.take();
                match (path, kind) {
                    (Some(path), Some(kind)) => self.add_asset_from_path(kind, path),
                    _ => {}
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.import_rx = None;
                self.import_kind = None;
                self.status = Some("Диалог импорта закрыт".to_owned());
                ctx.request_repaint();
            }
        }
    }

    pub fn start_import(&mut self, ctx: &Context, kind: AssetKind) {
        if self.import_rx.is_some() {
            self.status = Some("Дождитесь завершения текущего диалога".to_owned());
            return;
        }
        self.import_kind = Some(kind.clone());
        self.import_rx = Some(io::spawn_asset_picker(kind, ctx.clone()));
        self.status = Some("Выберите файл в системном диалоге…".to_owned());
    }

    pub fn is_importing(&self) -> bool {
        self.import_rx.is_some()
    }

    fn add_asset_from_path(&mut self, kind: AssetKind, path: PathBuf) {
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("asset")
            .trim();
        let base_name = if stem.is_empty() { "asset" } else { stem };
        let mut name = base_name.to_owned();
        let mut suffix = 2;
        while self
            .project
            .assets
            .iter()
            .any(|asset| asset.name.eq_ignore_ascii_case(&name))
        {
            name = format!("{base_name} {suffix}");
            suffix += 1;
        }

        let index = self.project.assets.len();
        self.project.assets.push(Asset {
            name,
            kind: kind.clone(),
            path: path.to_string_lossy().into_owned(),
        });
        self.asset_sources.push(Some(path.clone()));

        let plan = AssetPlan::build(&self.project);
        if let Some(planned) = plan.assets.get(index) {
            if let Some(asset) = self.project.assets.get_mut(index) {
                asset.path = planned.path.clone();
            }
        }

        // The first imported background is also the natural first scene step.
        if kind == AssetKind::Background && self.project.steps.is_empty() {
            self.insert_step(&AddTarget::Root, StepKind::Background);
        } else {
            self.selection = Selection::Asset(index);
        }
        self.status = Some(format!("Импортирован ассет «{}»", path.display()));
    }

    pub fn remove_asset(&mut self, index: usize) {
        if index >= self.project.assets.len() {
            return;
        }
        let removed = self.project.assets.remove(index);
        if index < self.asset_sources.len() {
            self.asset_sources.remove(index);
        }
        for character in &mut self.project.characters {
            character.sprites.retain(|name| name != &removed.name);
        }
        self.adjust_selection_after_remove(Selection::Asset(index));
    }

    pub fn add_character(&mut self) {
        let mut number = self.project.characters.len() + 1;
        let mut id = format!("char_{number}");
        while self
            .project
            .characters
            .iter()
            .any(|character| character.id == id)
        {
            number += 1;
            id = format!("char_{number}");
        }
        let color = self.project.theme.accent;
        self.project.characters.push(Character {
            id,
            name: format!("Персонаж {number}"),
            color,
            sprites: Vec::new(),
        });
        self.selection = Selection::Character(self.project.characters.len() - 1);
    }

    pub fn remove_character(&mut self, index: usize) {
        if index >= self.project.characters.len() {
            return;
        }
        self.project.characters.remove(index);
        self.adjust_selection_after_remove(Selection::Character(index));
    }

    pub fn add_menu_button(&mut self) {
        let count = self.project.gui.main_menu_buttons.len();
        let color = [
            self.project.theme.button_bg[0],
            self.project.theme.button_bg[1],
            self.project.theme.button_bg[2],
            235,
        ];
        self.project.gui.main_menu_buttons.push(MenuButton {
            label: format!("Кнопка {}", count + 1),
            action: "Start".to_owned(),
            x: 760.0,
            y: 430.0 + count as f32 * 72.0,
            w: 400.0,
            h: 54.0,
            color,
        });
        self.selection = Selection::MenuButton(count);
    }

    pub fn remove_menu_button(&mut self, index: usize) {
        if index >= self.project.gui.main_menu_buttons.len() {
            return;
        }
        self.project.gui.main_menu_buttons.remove(index);
        self.adjust_selection_after_remove(Selection::MenuButton(index));
    }

    fn adjust_selection_after_remove(&mut self, removed: Selection) {
        let replacement = match (&self.selection, &removed) {
            (Selection::Asset(selected), Selection::Asset(index)) => {
                if selected == index {
                    Selection::None
                } else if *selected > *index {
                    Selection::Asset(selected - 1)
                } else {
                    self.selection.clone()
                }
            }
            (Selection::Character(selected), Selection::Character(index)) => {
                if selected == index {
                    Selection::None
                } else if *selected > *index {
                    Selection::Character(selected - 1)
                } else {
                    self.selection.clone()
                }
            }
            (Selection::MenuButton(selected), Selection::MenuButton(index)) => {
                if selected == index {
                    Selection::None
                } else if *selected > *index {
                    Selection::MenuButton(selected - 1)
                } else {
                    self.selection.clone()
                }
            }
            _ => self.selection.clone(),
        };
        self.selection = replacement;
    }

    pub fn asset_texture(&mut self, ctx: &Context, index: usize) -> Option<TextureHandle> {
        let path = self
            .asset_sources
            .get(index)
            .and_then(|path| path.clone())
            .or_else(|| {
                let path = PathBuf::from(&self.project.assets.get(index)?.path);
                path.exists().then_some(path)
            })?;

        if let Some(cached) = self.textures.get(&path) {
            return cached.clone();
        }

        let texture = load_texture(ctx, &path);
        self.textures.insert(path, texture.clone());
        texture
    }

    pub fn asset_source(&self, index: usize) -> Option<&Path> {
        self.asset_sources
            .get(index)
            .and_then(|path| path.as_deref())
    }

    pub fn cover_texture(&mut self, ctx: &Context) -> Option<TextureHandle> {
        if let Some(texture) = &self.cover_texture {
            return Some(texture.clone());
        }
        let image = image::load_from_memory(include_bytes!("../assets/cover.png")).ok()?;
        let rgba = image.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        let texture = ctx.load_texture("modforge:cover", color, TextureOptions::LINEAR);
        self.cover_texture = Some(texture.clone());
        Some(texture)
    }
}

fn load_texture(ctx: &Context, path: &Path) -> Option<TextureHandle> {
    let image = match image::open(path) {
        Ok(image) => image,
        Err(err) => {
            log::warn!("cannot load image {}: {err}", path.display());
            return None;
        }
    };
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Some(ctx.load_texture(
        format!("modforge:{}", path.display()),
        color_image,
        TextureOptions::LINEAR,
    ))
}
