mod files;
mod tutorial;

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, Context, Margin, RichText, Rounding, Stroke, TopBottomPanel, Ui,
};

use crate::editor::{AddTarget, Editor, EditorMode, StepKind};
use crate::model::Project;
use crate::player::{AudioEngine, Player};
use crate::theme::{self, display_family, with_alpha, AppTheme};
use crate::widgets;

use files::{FileAction, PendingDialog};

const THEME_SAVE_DELAY: Duration = Duration::from_millis(280);

pub struct App {
    theme: AppTheme,
    editor: Editor,
    theme_window_open: bool,
    theme_dirty_at: Option<Instant>,
    mode: EditorMode,
    show_grid: bool,
    confirm_new: bool,
    tutorial_open: bool,
    tutorial_step: usize,
    game_mode: bool,
    audio: AudioEngine,
    player: Option<Player>,
    pending_dialog: Option<PendingDialog>,
    error: Option<String>,
}

impl App {
    pub fn new(theme: AppTheme) -> Self {
        let needs_seed = theme::theme_path()
            .map(|path| !path.exists())
            .unwrap_or(false);
        if needs_seed {
            if let Err(err) = theme.save_to_disk() {
                log::warn!("could not create initial theme.json: {err}");
            }
        }

        let project = Project {
            name: "Новый проект".to_owned(),
            version: "0.1.0".to_owned(),
            theme: theme.clone(),
            ..Default::default()
        };
        let audio = AudioEngine::new();
        if !audio.available() {
            log::warn!("audio is unavailable; player will run muted");
        }

        Self {
            theme,
            editor: Editor::new(project),
            theme_window_open: false,
            theme_dirty_at: None,
            mode: EditorMode::Scene,
            show_grid: true,
            confirm_new: false,
            tutorial_open: false,
            tutorial_step: 0,
            game_mode: false,
            audio,
            player: None,
            pending_dialog: None,
            error: None,
        }
    }

    fn top_bar(&mut self, ctx: &Context) {
        let theme = self.theme.clone();
        let busy = self.pending_dialog.is_some() || self.editor.is_importing();
        let can_play = !self.editor.project.steps.is_empty();
        let mut open_theme = false;
        let mut selected_mode = self.mode;
        let mut start_new = false;
        let mut start_open = false;
        let mut start_save = false;
        let mut start_import_renpy = false;
        let mut start_play = false;
        let mut start_export = false;
        let mut start_build_exe = false;
        let mut start_tutorial = false;

        TopBottomPanel::top("top")
            .frame(
                egui::Frame::none()
                    .fill(theme.panel_color())
                    .inner_margin(Margin::symmetric(14.0, 9.0))
                    .stroke(Stroke::new(1.0_f32, theme.border_color())),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;

                    ui.label(RichText::new("◆").size(17.0).color(theme.accent_color()));
                    ui.label(
                        RichText::new("RenPy ModForge")
                            .family(display_family())
                            .size(15.0)
                            .color(theme.text_color()),
                    );

                    ui.separator();
                    egui::Frame::none()
                        .fill(theme.input_color())
                        .rounding(Rounding::same(theme.button_radius))
                        .stroke(Stroke::new(1.0_f32, theme.border_color()))
                        .inner_margin(Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("ПРОЕКТ")
                                        .size(8.5)
                                        .color(theme.muted_color())
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new(short(self.editor.project_name(), 24))
                                        .size(11.0)
                                        .color(theme.text_color()),
                                );
                            });
                        });

                    ui.separator();
                    if widgets::controls::toolbar_button(ui, "+ Новый", &theme, !busy)
                        .on_hover_text("Создать пустой проект")
                        .clicked()
                    {
                        start_new = true;
                    }
                    if widgets::controls::toolbar_button(ui, "↑ Открыть", &theme, !busy)
                        .on_hover_text("Открыть .modforge")
                        .clicked()
                    {
                        start_open = true;
                    }
                    if widgets::controls::toolbar_button(ui, "↓ Сохранить", &theme, !busy)
                        .on_hover_text("Сохранить .modforge и ассеты")
                        .clicked()
                    {
                        start_save = true;
                    }
                    if widgets::controls::toolbar_button(ui, "↻ Ren'Py", &theme, !busy)
                        .on_hover_text("Импортировать существующий Ren'Py проект")
                        .clicked()
                    {
                        start_import_renpy = true;
                    }

                    ui.separator();
                    mode_switch(ui, &mut selected_mode, &theme);

                    ui.separator();
                    if widgets::controls::primary_button(ui, "🎨 Тема", &theme, !busy).clicked()
                    {
                        open_theme = true;
                    }
                    if widgets::controls::toolbar_button(ui, "🎓 Обучение", &theme, !busy).clicked()
                    {
                        start_tutorial = true;
                    }

                    let play_response = widgets::controls::primary_button(
                        ui,
                        "▶ Играть",
                        &theme,
                        !busy && can_play,
                    );
                    let play_response = if can_play {
                        play_response
                    } else {
                        play_response.on_hover_text("Добавьте хотя бы один шаг")
                    };
                    if play_response.clicked() {
                        start_play = true;
                    }

                    let export = widgets::controls::toolbar_button(
                        ui,
                        "↓ Экспорт мода (.zip)",
                        &theme,
                        !busy,
                    );
                    if export.clicked() {
                        start_export = true;
                    }
                    if widgets::controls::toolbar_button(
                        ui,
                        "↓ Собрать .exe",
                        &theme,
                        !busy && can_play,
                    )
                    .on_hover_text("Собрать одиночный .exe с встроенной игрой")
                    .clicked()
                    {
                        start_build_exe = true;
                    }

                    if !self.audio.available() {
                        egui::Frame::none()
                            .fill(with_alpha(Color32::from_rgb(0xf0, 0x90, 0x60), 26))
                            .rounding(Rounding::same(5.0))
                            .stroke(Stroke::new(
                                1.0_f32,
                                with_alpha(Color32::from_rgb(0xf0, 0x90, 0x60), 90),
                            ))
                            .inner_margin(Margin::symmetric(7.0, 3.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("🔇 звук недоступен")
                                        .size(10.0)
                                        .color(Color32::from_rgb(0xf0, 0x90, 0x60)),
                                );
                            });
                    }
                });
            });

        self.mode = selected_mode;
        if open_theme {
            self.theme_window_open = true;
        }
        if start_tutorial {
            self.tutorial_open = true;
            self.tutorial_step = 0;
        }
        if start_new {
            self.confirm_new = true;
        }
        if start_open {
            self.start_dialog(ctx, FileAction::OpenProject);
        }
        if start_save {
            self.start_dialog(ctx, FileAction::SaveProject);
        }
        if start_import_renpy {
            self.start_dialog(ctx, FileAction::ImportRenpy);
        }
        if start_play {
            self.start_player();
        }
        if start_export {
            self.start_dialog(ctx, FileAction::ExportZip);
        }
        if start_build_exe {
            self.start_dialog(ctx, FileAction::BuildGameExe);
        }
    }

    fn start_player(&mut self) {
        if self.editor.project.steps.is_empty() {
            self.editor.status = Some("Добавьте шаг, чтобы запустить плеер".to_owned());
            return;
        }
        self.audio.stop();
        let mut player = Player::new(
            self.editor.project.clone(),
            self.editor.asset_sources.clone(),
        );
        player.start(&mut self.audio);
        self.player = Some(player);
    }

    fn central_panel(&mut self, ctx: &Context) {
        let theme = self.theme.clone();
        let mut show_grid = self.show_grid;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme.panel_color())
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .stroke(Stroke::new(1.0_f32, theme.border_color())),
            )
            .show(ctx, |ui| {
                widgets::canvas::show(ui, &mut self.editor, &theme, self.mode, &mut show_grid);
            });

        self.show_grid = show_grid;
    }

    fn flush_theme(&mut self, ctx: &Context) {
        let Some(dirty_since) = self.theme_dirty_at else {
            return;
        };

        if dirty_since.elapsed() >= THEME_SAVE_DELAY {
            if let Err(err) = self.theme.save_to_disk() {
                log::warn!("could not save theme.json: {err}");
            }
            self.theme_dirty_at = None;
        } else {
            ctx.request_repaint_after(THEME_SAVE_DELAY - dirty_since.elapsed());
        }
    }
}

impl App {
    pub fn new_game(
        theme: AppTheme,
        project: crate::model::Project,
        sources: Vec<Option<std::path::PathBuf>>,
    ) -> Self {
        let mut app = Self::new(theme);
        app.editor = Editor::from_project(project, sources);
        app.game_mode = true;
        app.start_player();
        app
    }

    fn game_update(&mut self, ctx: &Context) {
        if let Some(mut player) = self.player.take() {
            player.ui_game(ctx, &mut self.audio, &self.theme);
            self.player = Some(player);
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if self.game_mode {
            self.game_update(ctx);
            return;
        }
        if ctx.input(|input| input.key_pressed(egui::Key::F1)) {
            self.tutorial_open = true;
            self.tutorial_step = 0;
        }
        self.poll_dialog(ctx);
        self.editor.poll_import(ctx);
        self.top_bar(ctx);

        let theme_result = theme::theme_window(
            ctx,
            &mut self.theme,
            &mut self.theme_window_open,
            Some(&self.editor.project.theme),
        );
        if theme_result.changed {
            self.theme.apply(ctx);
            self.theme_dirty_at = Some(Instant::now());
        }
        if theme_result.export {
            self.start_dialog(ctx, FileAction::ExportTheme);
        }
        if theme_result.import {
            self.start_dialog(ctx, FileAction::ImportTheme);
        }

        let theme = self.theme.clone();
        egui::SidePanel::left("left")
            .resizable(true)
            .default_width(280.0)
            .width_range(260.0..=360.0)
            .frame(
                egui::Frame::none()
                    .fill(theme.panel_color())
                    .inner_margin(Margin::symmetric(12.0, 10.0))
                    .stroke(Stroke::new(1.0_f32, theme.border_color())),
            )
            .show(ctx, |ui| {
                widgets::sidebar::show(ui, &mut self.editor, &theme);
            });

        egui::SidePanel::right("right")
            .resizable(true)
            .default_width(340.0)
            .width_range(300.0..=400.0)
            .frame(
                egui::Frame::none()
                    .fill(theme.panel_color())
                    .inner_margin(Margin::symmetric(12.0, 10.0))
                    .stroke(Stroke::new(1.0_f32, theme.border_color())),
            )
            .show(ctx, |ui| {
                widgets::inspector::show(ui, &mut self.editor, &theme);
            });

        self.central_panel(ctx);

        add_step_window(ctx, &mut self.editor, &theme);
        confirm_new_window(ctx, self, &theme);
        tutorial::show(ctx, self, &theme);
        self.player_window(ctx);
        error_dialog(ctx, self, &theme);
        self.flush_theme(ctx);
    }
}

impl App {
    fn player_window(&mut self, ctx: &Context) {
        let Some(mut player) = self.player.take() else {
            return;
        };
        let mut open = true;
        player.ui(ctx, &mut self.audio, &self.theme, &mut open);
        if open {
            self.player = Some(player);
        } else {
            self.audio.stop();
        }
    }
}

fn add_step_window(ctx: &Context, editor: &mut Editor, theme: &AppTheme) {
    let Some(target) = editor.pending_add.clone() else {
        return;
    };
    let mut close = false;

    egui::Window::new("Добавить шаг")
        .id(egui::Id::new("add_step_window"))
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            let destination = match &target {
                AddTarget::Root => "в конец сценария".to_owned(),
                AddTarget::Then(_) => "в ветку then".to_owned(),
                AddTarget::Else(_) => "в ветку else".to_owned(),
            };
            ui.label(
                RichText::new(format!("Куда: {destination}"))
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            ui.add_space(6.0);

            egui::Grid::new("add_step_grid")
                .num_columns(2)
                .spacing([8.0, 8.0])
                .show(ui, |ui| {
                    for (index, kind) in StepKind::ALL.into_iter().enumerate() {
                        if widgets::controls::step_button(ui, "", kind.label(), theme, 156.0)
                            .clicked()
                        {
                            editor.insert_step(&target, kind);
                            close = true;
                        }
                        if index % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });

            ui.add_space(6.0);
            if ui.button("Отмена").clicked() {
                close = true;
            }
        });

    if close {
        editor.pending_add = None;
    }
}

fn confirm_new_window(ctx: &Context, app: &mut App, theme: &AppTheme) {
    if !app.confirm_new {
        return;
    }
    let mut close = false;
    let mut confirm = false;

    egui::Window::new("Новый проект")
        .id(egui::Id::new("confirm_new_window"))
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Начать новый проект?")
                    .family(display_family())
                    .size(16.0)
                    .color(theme.text_color()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Несохранённые изменения текущего проекта будут потеряны.")
                    .size(11.0)
                    .color(theme.muted_color()),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Создать").clicked() {
                    confirm = true;
                }
                if ui.button("Отмена").clicked() {
                    close = true;
                }
            });
        });

    if confirm {
        app.editor.reset(app.theme.clone());
        app.mode = EditorMode::Scene;
        app.confirm_new = false;
        app.player = None;
        app.pending_dialog = None;
        app.audio.stop();
    } else if close {
        app.confirm_new = false;
    }
}

fn error_dialog(ctx: &Context, app: &mut App, theme: &AppTheme) {
    let Some(message) = app.error.clone() else {
        return;
    };
    let mut close = false;
    egui::Window::new("Ошибка")
        .id(egui::Id::new("error_dialog"))
        .collapsible(false)
        .resizable(true)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label(RichText::new(message).size(11.5).color(theme.text_color()));
            ui.add_space(8.0);
            if ui.button("Закрыть").clicked() {
                close = true;
            }
        });
    if close {
        app.error = None;
    }
}

fn mode_switch(ui: &mut Ui, mode: &mut EditorMode, theme: &AppTheme) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for candidate in EditorMode::ALL {
            let selected = *mode == candidate;
            if widgets::controls::tab_button(ui, candidate.label(), selected, theme).clicked() {
                *mode = candidate;
            }
        }
    });
}

fn short(value: &str, limit: usize) -> String {
    let mut result = value.chars().take(limit).collect::<String>();
    if value.chars().count() > limit {
        result.push('…');
    }
    result
}
