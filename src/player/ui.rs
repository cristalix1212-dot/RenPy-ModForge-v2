use std::time::Instant;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Rect, RichText, Rounding, Sense, Stroke, Ui,
};

use crate::theme::{blend, display_family, with_alpha, AppTheme};

use super::{AudioEngine, Phase, Player};

pub(super) fn show(
    player: &mut Player,
    ctx: &egui::Context,
    audio: &mut AudioEngine,
    theme: &AppTheme,
    open: &mut bool,
) {
    egui::Window::new("▶ Плеер")
        .id(egui::Id::new("player_window"))
        .open(open)
        .collapsible(false)
        .resizable(true)
        .default_size([1280.0, 860.0])
        .min_width(760.0)
        .show(ctx, |ui| {
            contents(ui, player, ctx, audio, theme);
        });
}

pub(super) fn game(
    player: &mut Player,
    ctx: &egui::Context,
    audio: &mut AudioEngine,
    theme: &AppTheme,
) {
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(theme.canvas_color()))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&player.project.name)
                        .size(12.0)
                        .color(theme.muted_color()),
                );
                contents(ui, player, ctx, audio, theme);
            });
        });
}

fn contents(
    ui: &mut Ui,
    player: &mut Player,
    ctx: &egui::Context,
    audio: &mut AudioEngine,
    theme: &AppTheme,
) {
    player_controls(ui, player, audio, theme);
    ui.add_space(6.0);

    let available = ui.available_size();
    let max_height = (available.y - 160.0).max(180.0);
    let stage_width = available.x.min(max_height * 16.0 / 9.0);
    let stage_height = stage_width * 9.0 / 16.0;
    let stage = ui
        .vertical_centered(|ui| {
            ui.allocate_exact_size(vec2(stage_width, stage_height), Sense::hover())
                .0
        })
        .inner;

    let response = ui.interact(stage, ui.id().with("player_stage"), Sense::click());
    if response.clicked() {
        player.click(audio);
    }
    if response.hovered() && !matches!(player.phase, Phase::Choice | Phase::Finished) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    draw_stage(ui, player, ctx, stage);

    if player.phase == Phase::Choice {
        draw_choices(ui, player, audio, theme);
    }
    if player.phase == Phase::Finished {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("↻ Начать заново").clicked() {
                player.restart(audio);
            }
        });
    }

    ui.add_space(4.0);
    if let Some(status) = player.status.clone() {
        ui.label(RichText::new(status).size(10.0).color(theme.muted_color()));
    }

    egui::CollapsingHeader::new(
        RichText::new("Сохранения · слоты 1–6")
            .size(11.0)
            .color(theme.text_color()),
    )
    .id_salt("player_saves")
    .default_open(false)
    .show(ui, |ui| {
        egui::Grid::new("player_slots")
            .num_columns(3)
            .spacing([10.0, 5.0])
            .show(ui, |ui| {
                for slot in 1..=6 {
                    ui.label(
                        RichText::new(format!("Слот {slot}"))
                            .size(10.0)
                            .color(theme.muted_color()),
                    );
                    if ui.small_button("Сохранить").clicked() {
                        if let Err(err) = player.save_slot(slot) {
                            player.status = Some(err);
                        }
                    }
                    if ui.small_button("Загрузить").clicked() {
                        if let Err(err) = player.load_slot(slot, audio) {
                            player.status = Some(err);
                        }
                    }
                    ui.end_row();
                }
            });
    });
}

fn player_controls(ui: &mut Ui, player: &mut Player, audio: &mut AudioEngine, theme: &AppTheme) {
    ui.horizontal_wrapped(|ui| {
        let back = ui.add_enabled(
            player.can_back(),
            egui::Button::new(RichText::new("◀ Назад").size(11.0)),
        );
        if back.clicked() {
            player.back(audio);
        }
        if ui.button("↻ Заново").clicked() {
            player.restart(audio);
        }
        ui.separator();
        ui.label(
            RichText::new(format!(
                "Шаг {} · {}",
                player.pc + 1,
                match player.phase {
                    Phase::Typing => "печатается",
                    Phase::Waiting => "ожидание",
                    Phase::Choice => "выбор",
                    Phase::Finished => "конец",
                }
            ))
            .size(10.0)
            .color(theme.muted_color()),
        );
        if !audio.available() {
            ui.label(
                RichText::new("🔇 звук недоступен")
                    .size(10.0)
                    .color(Color32::from_rgb(0xf0, 0x90, 0x60)),
            );
        }
    });
}

fn draw_stage(ui: &mut Ui, player: &mut Player, ctx: &egui::Context, stage: Rect) {
    let stage_scale = stage.width() / 1920.0;
    let now = Instant::now();
    let shake = player
        .effect
        .as_ref()
        .map(|(kind, until)| {
            let remaining = until.saturating_duration_since(now).as_secs_f32();
            let amplitude = (remaining / 0.28).clamp(0.0, 1.0) * 7.0;
            let phase = remaining * 120.0;
            if kind == "vpunch" {
                vec2(0.0, phase.sin() * amplitude)
            } else {
                vec2(phase.sin() * amplitude, 0.0)
            }
        })
        .unwrap_or_default();
    let draw_rect = stage.translate(shake);
    let painter = ui.painter_at(stage);
    let project_theme = player.project.theme.clone();

    painter.rect_filled(draw_rect, Rounding::same(2.0), project_theme.canvas_color());

    let background = player.scene.background.clone();
    let background_texture = background
        .as_deref()
        .and_then(|asset| player.texture(ctx, asset));
    if let Some(texture) = &background_texture {
        painter.image(
            texture.id(),
            draw_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    let mut sprites = player.scene.sprites.clone();
    sprites.sort_by_key(|sprite| sprite.zorder);
    for sprite in &sprites {
        let Some(texture) = player.texture(ctx, &sprite.asset) else {
            continue;
        };
        let size = texture.size_vec2();
        let width = size.x * sprite.scale.max(0.01) * stage_scale;
        let height = size.y * sprite.scale.max(0.01) * stage_scale;
        let rect = Rect::from_min_size(
            draw_rect.min + vec2(sprite.x * stage_scale, sprite.y * stage_scale),
            vec2(width, height),
        );
        painter.image(
            texture.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    if player.finished {
        painter.text(
            draw_rect.center(),
            Align2::CENTER_CENTER,
            "КОНЕЦ",
            FontId::new(34.0 * stage_scale, display_family()),
            project_theme.text_color(),
        );
    } else {
        draw_say_box(&painter, player, &project_theme, draw_rect, stage_scale);
    }

    if let Some((_, until)) = &player.effect {
        let remaining = until.saturating_duration_since(now).as_secs_f32();
        let alpha = (remaining / 0.28).clamp(0.0, 1.0);
        painter.rect_filled(
            draw_rect,
            Rounding::same(2.0),
            with_alpha(Color32::from_rgb(0xe8, 0x30, 0x30), (alpha * 45.0) as u8),
        );
    }
}

fn draw_say_box(
    painter: &egui::Painter,
    player: &Player,
    theme: &AppTheme,
    stage: Rect,
    scale: f32,
) {
    let say = &player.project.gui.say_window;
    let rect = Rect::from_min_size(
        stage.min + vec2(say.x * scale, say.y * scale),
        vec2(say.w * scale, say.h * scale),
    )
    .intersect(stage);
    if rect.width() < 4.0 || rect.height() < 4.0 {
        return;
    }

    painter.rect(
        rect,
        Rounding::same(4.0),
        AppTheme::rgba(say.color),
        Stroke::new(1.0_f32, with_alpha(theme.accent_color(), 45)),
    );

    if let Some(speaker) = &player.speaker {
        painter.text(
            rect.left_top() + vec2(28.0 * scale, 16.0 * scale),
            Align2::LEFT_TOP,
            speaker,
            FontId::new((say.font_size + 4.0).max(10.0) * scale, display_family()),
            theme.accent_color(),
        );
    }

    let text_color = AppTheme::rgba(say.text_color);
    let wrap_width = (rect.width() - 56.0 * scale).max(40.0);
    let galley = painter.layout(
        player.typer.visible().to_owned(),
        FontId::new(
            say.font_size.max(8.0) * scale,
            egui::FontFamily::Proportional,
        ),
        text_color,
        wrap_width,
    );
    painter.galley(
        rect.left_top() + vec2(28.0 * scale, 50.0 * scale),
        galley,
        text_color,
    );
}

fn draw_choices(ui: &mut Ui, player: &mut Player, audio: &mut AudioEngine, theme: &AppTheme) {
    let Some(options) = player.choices.clone() else {
        return;
    };
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        for (index, option) in options.iter().enumerate() {
            let button = egui::Button::new(
                RichText::new(&option.text)
                    .size(12.0)
                    .color(theme.text_color()),
            )
            .fill(blend(
                AppTheme::rgba(theme.button_bg),
                theme.accent_color(),
                0.08,
            ))
            .stroke(Stroke::new(1.0_f32, theme.border_color()))
            .rounding(Rounding::same(theme.button_radius))
            .min_size(vec2(560.0_f32.min(ui.available_width()), 32.0));
            if ui.add(button).clicked() {
                player.choose(index, audio);
                break;
            }
        }
    });
}
