mod audio;
mod program;
mod slots;
mod typewriter;
mod ui;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{Context, TextureHandle, TextureOptions};

use crate::model::{ChoiceOption, CmpOp, Project, Step};
use crate::translit;

pub use audio::AudioEngine;
use program::{Instruction, Program};
use typewriter::Typewriter;

const TYPE_SPEED: f32 = 45.0;
const SCREAMER_TIME_MS: u64 = 280;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Typing,
    Waiting,
    Choice,
    Finished,
}

#[derive(Clone, Debug)]
pub struct SpriteInstance {
    pub asset: String,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub zorder: i32,
}

#[derive(Clone, Debug)]
pub struct MusicState {
    pub asset: String,
    pub looped: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SceneState {
    pub background: Option<String>,
    pub sprites: Vec<SpriteInstance>,
    pub music: Option<MusicState>,
}

#[derive(Clone)]
struct Snapshot {
    pc: usize,
    variables: HashMap<String, i64>,
    scene: SceneState,
    speaker: Option<String>,
    text: String,
    choices: Option<Vec<ChoiceOption>>,
    finished: bool,
}

pub struct Player {
    pub project: Project,
    program: Program,
    asset_sources: Vec<Option<PathBuf>>,
    pub pc: usize,
    pub variables: HashMap<String, i64>,
    pub scene: SceneState,
    pub speaker: Option<String>,
    pub typer: Typewriter,
    pub choices: Option<Vec<ChoiceOption>>,
    pub phase: Phase,
    history: Vec<Snapshot>,
    pub finished: bool,
    pub effect: Option<(String, Instant)>,
    textures: HashMap<PathBuf, Option<TextureHandle>>,
    pub status: Option<String>,
}

impl Player {
    pub fn new(project: Project, asset_sources: Vec<Option<PathBuf>>) -> Self {
        let program = Program::compile(&project);
        Self {
            project,
            program,
            asset_sources,
            pc: 0,
            variables: HashMap::new(),
            scene: SceneState::default(),
            speaker: None,
            typer: Typewriter::new(""),
            choices: None,
            phase: Phase::Finished,
            history: Vec::new(),
            finished: false,
            effect: None,
            textures: HashMap::new(),
            status: None,
        }
    }

    pub fn start(&mut self, audio: &mut AudioEngine) {
        audio.stop();
        self.pc = 0;
        self.variables.clear();
        self.scene = SceneState::default();
        self.speaker = None;
        self.choices = None;
        self.history.clear();
        self.finished = false;
        self.effect = None;
        self.status = None;
        self.typer = Typewriter::new("");
        self.execute_until_visible(audio);
    }

    pub fn tick(&mut self, ctx: &Context) {
        let dt = ctx.input(|input| input.stable_dt);
        let now = Instant::now();
        if self.phase == Phase::Typing {
            self.typer.tick(dt, now, TYPE_SPEED);
            if self.typer.is_done() {
                self.phase = Phase::Waiting;
            } else {
                ctx.request_repaint();
            }
        }
        if let Some((_, until)) = &self.effect {
            if now >= *until {
                self.effect = None;
            } else {
                ctx.request_repaint();
            }
        }
    }

    pub fn click(&mut self, audio: &mut AudioEngine) {
        match self.phase {
            Phase::Typing => {
                self.typer.finish();
                self.phase = Phase::Waiting;
            }
            Phase::Waiting => {
                self.pc = self.pc.saturating_add(1);
                self.execute_until_visible(audio);
            }
            Phase::Choice | Phase::Finished => {}
        }
    }

    pub fn choose(&mut self, index: usize, audio: &mut AudioEngine) {
        if self.phase != Phase::Choice {
            return;
        }
        let Some(options) = &self.choices else {
            return;
        };
        let Some(option) = options.get(index).cloned() else {
            return;
        };
        if let Some((name, value)) = option.set_var {
            self.set_variable(&name, value);
        }
        self.choices = None;
        self.pc = self.pc.saturating_add(1);
        self.execute_until_visible(audio);
    }

    pub fn back(&mut self, audio: &mut AudioEngine) {
        if self.history.len() < 2 {
            return;
        }
        self.history.pop();
        let previous = self
            .history
            .pop()
            .expect("history has at least two entries");
        self.restore_snapshot(previous.clone());
        self.history.push(previous);
        self.sync_music(audio);
    }

    pub fn restart(&mut self, audio: &mut AudioEngine) {
        self.start(audio);
    }

    pub fn can_back(&self) -> bool {
        self.history.len() > 1
    }

    pub fn ui(
        &mut self,
        ctx: &Context,
        audio: &mut AudioEngine,
        theme: &crate::theme::AppTheme,
        open: &mut bool,
    ) {
        self.tick(ctx);
        ui::show(self, ctx, audio, theme, open);
    }

    pub fn ui_game(
        &mut self,
        ctx: &Context,
        audio: &mut AudioEngine,
        theme: &crate::theme::AppTheme,
    ) {
        self.tick(ctx);
        ui::game(self, ctx, audio, theme);
    }

    fn execute_until_visible(&mut self, audio: &mut AudioEngine) {
        for _ in 0..20_000 {
            let Some(instruction) = self.program.instructions.get(self.pc).cloned() else {
                self.finish();
                return;
            };

            match instruction {
                Instruction::Jump(target) => self.pc = target,
                Instruction::Condition {
                    var,
                    cmp,
                    value,
                    then_pc,
                    else_pc,
                    ..
                } => {
                    let actual = self.variable(&var);
                    let truth = compare(actual, &cmp, value);
                    self.variables
                        .insert(branch_key(self.pc), if truth { 1 } else { 0 });
                    self.pc = if truth { then_pc } else { else_pc };
                }
                Instruction::Random {
                    chance,
                    then_pc,
                    else_pc,
                    ..
                } => {
                    let truth = random_percent() <= chance.clamp(1, 100);
                    self.variables
                        .insert(branch_key(self.pc), if truth { 1 } else { 0 });
                    self.pc = if truth { then_pc } else { else_pc };
                }
                Instruction::Step(step) => match step {
                    Step::Background { asset, .. } => {
                        self.scene.background = Some(asset);
                        self.scene.sprites.clear();
                        self.pc += 1;
                    }
                    Step::Sprite {
                        asset,
                        x,
                        y,
                        scale,
                        zorder,
                        ..
                    } => {
                        self.scene.sprites.retain(|sprite| sprite.asset != asset);
                        self.scene.sprites.push(SpriteInstance {
                            asset,
                            x,
                            y,
                            scale,
                            zorder,
                        });
                        self.pc += 1;
                    }
                    Step::Say { character_id, text } => {
                        self.speaker = speaker_name(&self.project, &character_id);
                        self.typer = Typewriter::new(&text);
                        self.choices = None;
                        self.phase = Phase::Typing;
                        self.push_snapshot();
                        return;
                    }
                    Step::Choice { prompt, options } => {
                        self.speaker = None;
                        self.typer = Typewriter::restored(&prompt);
                        self.choices = Some(options);
                        self.phase = Phase::Choice;
                        self.push_snapshot();
                        return;
                    }
                    Step::Variable { name, op, value } => {
                        self.apply_variable(&name, &op, value);
                        self.pc += 1;
                    }
                    Step::Music { asset, looped } => {
                        self.scene.music = Some(MusicState {
                            asset: asset.clone(),
                            looped,
                        });
                        self.play_music(audio, &asset, looped);
                        self.pc += 1;
                    }
                    Step::StopMusic => {
                        self.scene.music = None;
                        audio.stop();
                        self.pc += 1;
                    }
                    Step::Screamer { effect } => {
                        self.effect = Some((
                            effect,
                            Instant::now() + Duration::from_millis(SCREAMER_TIME_MS),
                        ));
                        self.pc += 1;
                    }
                    Step::Raw { .. } => {
                        log::warn!("player skips Raw step at pc {}", self.pc);
                        self.pc += 1;
                    }
                    Step::Condition { .. } | Step::Random { .. } => {
                        self.pc += 1;
                    }
                },
            }
        }
        self.status = Some("Превышен лимит выполнения шагов".to_owned());
        self.finish();
    }

    fn finish(&mut self) {
        self.finished = true;
        self.choices = None;
        self.speaker = None;
        self.typer = Typewriter::restored("Конец.");
        self.phase = Phase::Finished;
    }

    fn push_snapshot(&mut self) {
        self.history.push(Snapshot {
            pc: self.pc,
            variables: self.variables.clone(),
            scene: self.scene.clone(),
            speaker: self.speaker.clone(),
            text: self.typer.full().to_owned(),
            choices: self.choices.clone(),
            finished: self.finished,
        });
        if self.history.len() > 200 {
            self.history.remove(0);
        }
    }

    fn restore_snapshot(&mut self, snapshot: Snapshot) {
        self.pc = snapshot.pc;
        self.variables = snapshot.variables;
        self.scene = snapshot.scene;
        self.speaker = snapshot.speaker;
        self.typer = Typewriter::restored(&snapshot.text);
        self.choices = snapshot.choices;
        self.finished = snapshot.finished;
        self.effect = None;
        self.phase = if self.choices.is_some() {
            Phase::Choice
        } else if self.finished {
            Phase::Finished
        } else {
            Phase::Waiting
        };
    }

    fn replay_scene(&mut self, target: usize) {
        let mut index = 0;
        for _ in 0..20_000 {
            if index >= target || index >= self.program.instructions.len() {
                break;
            }
            let Some(instruction) = self.program.instructions.get(index).cloned() else {
                break;
            };
            match instruction {
                Instruction::Jump(target) => index = target,
                Instruction::Condition {
                    var,
                    cmp,
                    value,
                    then_pc,
                    else_pc,
                    end_pc,
                } => {
                    let stored = self.variables.get(&branch_key(index)).copied();
                    let in_then = target >= then_pc && target < else_pc;
                    let in_else = target >= else_pc && target < end_pc;
                    let truth = if let Some(stored) = stored {
                        stored != 0
                    } else if in_then {
                        true
                    } else if in_else {
                        false
                    } else {
                        compare(self.variable(&var), &cmp, value)
                    };
                    index = if truth { then_pc } else { else_pc };
                }
                Instruction::Random {
                    chance,
                    then_pc,
                    else_pc,
                    end_pc,
                } => {
                    let stored = self.variables.get(&branch_key(index)).copied();
                    let in_then = target >= then_pc && target < else_pc;
                    let in_else = target >= else_pc && target < end_pc;
                    let truth = if let Some(stored) = stored {
                        stored != 0
                    } else if in_then {
                        true
                    } else if in_else {
                        false
                    } else {
                        random_percent() <= chance.clamp(1, 100)
                    };
                    index = if truth { then_pc } else { else_pc };
                }
                Instruction::Step(step) => {
                    match step {
                        Step::Background { asset, .. } => {
                            self.scene.background = Some(asset);
                            self.scene.sprites.clear();
                        }
                        Step::Sprite {
                            asset,
                            x,
                            y,
                            scale,
                            zorder,
                            ..
                        } => {
                            self.scene.sprites.retain(|sprite| sprite.asset != asset);
                            self.scene.sprites.push(SpriteInstance {
                                asset,
                                x,
                                y,
                                scale,
                                zorder,
                            });
                        }
                        Step::Music { asset, looped } => {
                            self.scene.music = Some(MusicState { asset, looped });
                        }
                        Step::StopMusic => {
                            self.scene.music = None;
                        }
                        _ => {}
                    }
                    index += 1;
                }
            }
        }
    }

    fn variable(&self, name: &str) -> i64 {
        let key = translit::variable_identifier(name);
        *self.variables.get(&key).unwrap_or(&0)
    }

    fn set_variable(&mut self, name: &str, value: i64) {
        let key = translit::variable_identifier(name);
        self.variables.insert(key, value);
    }

    fn apply_variable(&mut self, name: &str, op: &crate::model::VarOp, value: i64) {
        let key = translit::variable_identifier(name);
        let current = *self.variables.get(&key).unwrap_or(&0);
        let next = match op {
            crate::model::VarOp::Set => value,
            crate::model::VarOp::Add => current.saturating_add(value),
            crate::model::VarOp::Sub => current.saturating_sub(value),
        };
        self.variables.insert(key, next);
    }

    fn play_music(&mut self, audio: &mut AudioEngine, asset: &str, looped: bool) {
        let Some(path) = self.asset_source(asset) else {
            log::warn!("music asset `{asset}` has no source path");
            return;
        };
        if let Err(err) = audio.play_music(&path, looped) {
            log::warn!("music playback failed: {err}");
            self.status = Some(err);
        }
    }

    fn sync_music(&mut self, audio: &mut AudioEngine) {
        match self.scene.music.clone() {
            Some(music) => self.play_music(audio, &music.asset, music.looped),
            None => audio.stop(),
        }
    }

    fn asset_source(&self, asset_name: &str) -> Option<PathBuf> {
        let index = self
            .project
            .assets
            .iter()
            .position(|asset| asset.name == asset_name)?;
        self.asset_sources
            .get(index)
            .and_then(|path| path.clone())
            .or_else(|| {
                let path = PathBuf::from(&self.project.assets[index].path);
                path.is_file().then_some(path)
            })
    }

    fn texture(&mut self, ctx: &Context, asset_name: &str) -> Option<TextureHandle> {
        let Some(path) = self.asset_source(asset_name) else {
            log::warn!("player asset `{asset_name}` has no source path");
            return None;
        };
        if let Some(cached) = self.textures.get(&path) {
            return cached.clone();
        }
        let texture = match image::open(&path) {
            Ok(image) => {
                let rgba = image.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color = eframe::egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                Some(ctx.load_texture(
                    format!("player:{}", path.display()),
                    color,
                    TextureOptions::LINEAR,
                ))
            }
            Err(err) => {
                log::warn!("cannot load player image {}: {err}", path.display());
                None
            }
        };
        self.textures.insert(path, texture.clone());
        texture
    }
}

fn speaker_name(project: &Project, character_id: &str) -> Option<String> {
    if character_id.trim().is_empty() {
        return None;
    }
    project
        .characters
        .iter()
        .find(|character| character.id == character_id)
        .map(|character| {
            if character.name.trim().is_empty() {
                character.id.clone()
            } else {
                character.name.clone()
            }
        })
        .or_else(|| Some(character_id.to_owned()))
}

fn compare(actual: i64, cmp: &CmpOp, value: i64) -> bool {
    match cmp {
        CmpOp::Eq => actual == value,
        CmpOp::Ne => actual != value,
        CmpOp::Lt => actual < value,
        CmpOp::Le => actual <= value,
        CmpOp::Gt => actual > value,
        CmpOp::Ge => actual >= value,
    }
}

fn random_percent() -> u8 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos())
        .unwrap_or(0);
    ((nanos % 100) + 1) as u8
}

fn branch_key(pc: usize) -> String {
    format!("__modforge_branch_{pc}")
}

#[cfg(test)]
mod tests;
