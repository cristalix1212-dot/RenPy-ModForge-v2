use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Project {
    pub name: String,
    pub version: String,
    pub theme: crate::theme::AppTheme,
    #[serde(default)]
    pub characters: Vec<Character>,
    #[serde(default)]
    pub assets: Vec<Asset>,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub gui: GuiConfig,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub color: [u8; 4],
    #[serde(default)]
    pub sprites: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub kind: AssetKind,
    pub path: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum AssetKind {
    Background,
    Sprite,
    Audio,
    Font,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind")]
pub enum Step {
    Background {
        asset: String,
        transition: String,
        duration: f32,
    },
    Sprite {
        asset: String,
        x: f32,
        y: f32,
        scale: f32,
        zorder: i32,
        #[serde(default)]
        transition: String,
    },
    Say {
        character_id: String,
        text: String,
    },
    Choice {
        prompt: String,
        options: Vec<ChoiceOption>,
    },
    Variable {
        name: String,
        op: VarOp,
        value: i64,
    },
    Condition {
        var: String,
        cmp: CmpOp,
        value: i64,
        #[serde(default)]
        then_branch: Vec<Step>,
        #[serde(default)]
        else_branch: Vec<Step>,
    },
    Random {
        chance: u8,
        then_branch: Vec<Step>,
        #[serde(default)]
        else_branch: Vec<Step>,
    },
    Screamer {
        effect: String,
    },
    Music {
        asset: String,
        #[serde(default)]
        looped: bool,
    },
    StopMusic,
    Raw {
        code: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChoiceOption {
    pub text: String,
    pub set_var: Option<(String, i64)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum VarOp {
    Set,
    Add,
    Sub,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GuiConfig {
    #[serde(default)]
    pub main_menu_buttons: Vec<MenuButton>,
    #[serde(default)]
    pub say_window: SayWindowStyle,
    #[serde(default)]
    pub quick_menu: QuickMenuStyle,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MenuButton {
    pub label: String,
    pub action: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [u8; 4],
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SayWindowStyle {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [u8; 4],
    pub text_color: [u8; 4],
    pub font_size: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct QuickMenuStyle {
    pub enabled: bool,
    pub x: f32,
    pub y: f32,
}

#[allow(dead_code)] // Used by the embedded player in stage 3.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SaveSlot {
    pub step_index: usize,
    pub variables: HashMap<String, i64>,
    pub timestamp: u64,
}

impl Default for SayWindowStyle {
    fn default() -> Self {
        Self {
            x: 100.0,
            y: 800.0,
            w: 1720.0,
            h: 220.0,
            color: [10, 12, 18, 220],
            text_color: [235, 240, 248, 255],
            font_size: 24.0,
        }
    }
}

impl Default for QuickMenuStyle {
    fn default() -> Self {
        Self {
            enabled: true,
            x: 1600.0,
            y: 1040.0,
        }
    }
}
