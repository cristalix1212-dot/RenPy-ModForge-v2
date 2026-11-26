use eframe::egui::{
    self, pos2, vec2, Align2, FontId, Rect, Rounding, Sense, Stroke, Ui,
};

use crate::editor::{Editor, Selection};
use crate::theme::{display_family, with_alpha};

use super::{contrast_text, design_rect, draw_selected, rgba};

pub(super) fn main_menu(ui: &mut Ui, editor: &mut Editor, canvas: Rect, scale: f32) {
    let theme = editor.project.theme.clone();
    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, Rounding::same(2.0), theme.canvas_color());
    let buttons = editor.project.gui.main_menu_buttons.clone();
    let name = project_name(&editor.project.name);

    painter.text(
        canvas.center() - vec2(0.0, canvas.height() * 0.31),
        Align2::CENTER_CENTER,
        name,
        FontId::new(72.0 * scale, display_family()),
        theme.text_color(),
    );
    painter.text(
        canvas.center() - vec2(0.0, canvas.height() * 0.22),
        Align2::CENTER_CENTER,
        format!("v{}", version(&editor.project.version)),
        FontId::new(22.0 * scale, egui::FontFamily::Proportional),
        theme.muted_color(),
    );

    if buttons.is_empty() {
        painter.text(
            canvas.center() + vec2(0.0, 20.0),
            Align2::CENTER_CENTER,
            "Добавьте кнопку главного меню в инспекторе",
            FontId::new(13.0 * scale, egui::FontFamily::Proportional),
            theme.muted_color(),
        );
    }

    for (index, button) in buttons.iter().enumerate() {
        let rect = design_rect(
            canvas,
            button.x,
            button.y,
            button.w.max(20.0),
            button.h.max(20.0),
            scale,
        )
        .intersect(canvas);
        if rect.width() < 2.0 || rect.height() < 2.0 {
            continue;
        }

        let fill = rgba(button.color);
        painter.rect(
            rect,
            Rounding::same(4.0),
            fill,
            Stroke::new(1.0_f32, with_alpha(theme.text_color(), 35)),
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            button.label.as_str(),
            FontId::new(
                (button.h * 0.42 * scale).clamp(8.0, 42.0),
                egui::FontFamily::Proportional,
            ),
            contrast_text(button.color, &theme),
        );
        if editor.selection == Selection::MenuButton(index) {
            draw_selected(&painter, rect, &theme);
        }

        let response = ui.interact(
            rect,
            ui.id().with(("menu_button", index)),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            editor.selection = Selection::MenuButton(index);
        }
        if response.dragged() {
            let delta = response.drag_delta() / scale.max(0.001);
            if let Some(button) = editor.project.gui.main_menu_buttons.get_mut(index) {
                button.x =
                    (button.x + delta.x).clamp(0.0, (1920.0 - button.w).max(0.0));
                button.y =
                    (button.y + delta.y).clamp(0.0, (1080.0 - button.h).max(0.0));
            }
            editor.selection = Selection::MenuButton(index);
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
}

pub(super) fn dialogue(ui: &mut Ui, editor: &mut Editor, canvas: Rect, scale: f32) {
    let theme = editor.project.theme.clone();
    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, Rounding::same(2.0), theme.canvas_color());
    let say = editor.project.gui.say_window.clone();
    let quick = editor.project.gui.quick_menu.clone();

    painter.text(
        pos2(canvas.left() + 24.0, canvas.top() + 24.0),
        Align2::LEFT_TOP,
        "Предпросмотр окна диалогов",
        FontId::new(12.0 * scale, egui::FontFamily::Proportional),
        theme.muted_color(),
    );

    let say_rect = design_rect(
        canvas,
        say.x,
        say.y,
        say.w.max(80.0),
        say.h.max(40.0),
        scale,
    )
    .intersect(canvas);
    if say_rect.width() > 2.0 && say_rect.height() > 2.0 {
        painter.rect(
            say_rect,
            Rounding::same(4.0),
            rgba(say.color),
            Stroke::new(1.0_f32, with_alpha(theme.accent_color(), 70)),
        );
        painter.text(
            say_rect.left_top() + vec2(28.0 * scale, 18.0 * scale),
            Align2::LEFT_TOP,
            "Персонаж",
            FontId::new(
                (say.font_size + 4.0).max(10.0) * scale,
                display_family(),
            ),
            theme.accent_color(),
        );
        painter.text(
            say_rect.left_top() + vec2(28.0 * scale, 54.0 * scale),
            Align2::LEFT_TOP,
            "Так будет выглядеть окно диалога.",
            FontId::new(
                say.font_size.max(8.0) * scale,
                egui::FontFamily::Proportional,
            ),
            rgba(say.text_color),
        );
        if editor.selection == Selection::SayWindow {
            draw_selected(&painter, say_rect, &theme);
        }

        let response = ui.interact(
            say_rect,
            ui.id().with("say_window_preview"),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            editor.selection = Selection::SayWindow;
        }
        if response.dragged() {
            let delta = response.drag_delta() / scale.max(0.001);
            editor.project.gui.say_window.x = (editor.project.gui.say_window.x + delta.x)
                .clamp(0.0, (1920.0 - editor.project.gui.say_window.w).max(0.0));
            editor.project.gui.say_window.y = (editor.project.gui.say_window.y + delta.y)
                .clamp(0.0, (1080.0 - editor.project.gui.say_window.h).max(0.0));
            editor.selection = Selection::SayWindow;
        }
    }

    if quick.enabled {
        let quick_rect = design_rect(
            canvas,
            quick.x,
            quick.y,
            500.0,
            32.0,
            scale,
        )
        .intersect(canvas);
        if quick_rect.width() > 2.0 && quick_rect.height() > 2.0 {
            painter.rect(
                quick_rect,
                Rounding::same(4.0),
                with_alpha(theme.panel_color(), 230),
                Stroke::new(1.0_f32, with_alpha(theme.border_color(), 160)),
            );
            painter.text(
                quick_rect.center(),
                Align2::CENTER_CENTER,
                "Назад · Пропуск · Авто · Сохранить · Меню",
                FontId::new(11.0 * scale, egui::FontFamily::Proportional),
                theme.muted_color(),
            );
            if editor.selection == Selection::QuickMenu {
                draw_selected(&painter, quick_rect, &theme);
            }
            let response = ui.interact(
                quick_rect,
                ui.id().with("quick_menu_preview"),
                Sense::click_and_drag(),
            );
            if response.clicked() {
                editor.selection = Selection::QuickMenu;
            }
            if response.dragged() {
                let delta = response.drag_delta() / scale.max(0.001);
                editor.project.gui.quick_menu.x = (editor.project.gui.quick_menu.x + delta.x)
                    .clamp(0.0, 1420.0);
                editor.project.gui.quick_menu.y = (editor.project.gui.quick_menu.y + delta.y)
                    .clamp(0.0, 1048.0);
                editor.selection = Selection::QuickMenu;
            }
        }
    } else {
        painter.text(
            canvas.center(),
            Align2::CENTER_CENTER,
            "Quick menu выключен",
            FontId::new(12.0 * scale, egui::FontFamily::Proportional),
            theme.muted_color(),
        );
    }
}

pub(super) fn settings(ui: &mut Ui, editor: &mut Editor, canvas: Rect, scale: f32) {
    let theme = editor.project.theme.clone();
    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, Rounding::same(2.0), theme.canvas_color());
    let card_size = vec2(1100.0 * scale, 560.0 * scale);
    let card = Rect::from_center_size(canvas.center(), card_size);

    painter.rect(
        card,
        Rounding::same(8.0),
        with_alpha(theme.panel_color(), 240),
        Stroke::new(1.0_f32, theme.border_color()),
    );
    painter.text(
        card.center() - vec2(0.0, 150.0 * scale),
        Align2::CENTER_CENTER,
        "Свойства проекта",
        FontId::new(30.0 * scale, display_family()),
        theme.text_color(),
    );
    painter.text(
        card.center() - vec2(0.0, 80.0 * scale),
        Align2::CENTER_CENTER,
        project_name(&editor.project.name),
        FontId::new(24.0 * scale, display_family()),
        theme.accent_color(),
    );
    painter.text(
        card.center() - vec2(0.0, 35.0 * scale),
        Align2::CENTER_CENTER,
        format!("Версия {}", version(&editor.project.version)),
        FontId::new(14.0 * scale, egui::FontFamily::Proportional),
        theme.muted_color(),
    );
    painter.text(
        card.center() + vec2(0.0, 30.0 * scale),
        Align2::CENTER_CENTER,
        format!(
            "{} шагов · {} ассетов · {} персонажей",
            count_steps(&editor.project.steps),
            editor.project.assets.len(),
            editor.project.characters.len()
        ),
        FontId::new(13.0 * scale, egui::FontFamily::Proportional),
        theme.muted_color(),
    );
    painter.text(
        card.center() + vec2(0.0, 90.0 * scale),
        Align2::CENTER_CENTER,
        "Название и версия редактируются в инспекторе",
        FontId::new(11.0 * scale, egui::FontFamily::Proportional),
        theme.muted_color(),
    );

    if editor.selection == Selection::ProjectSettings {
        draw_selected(&painter, card, &theme);
    }
    let response = ui.interact(
        card,
        ui.id().with("project_settings_preview"),
        Sense::click(),
    );
    if response.clicked() {
        editor.selection = Selection::ProjectSettings;
    }
}

fn project_name(name: &str) -> &str {
    match name.trim() {
        "" => "Без имени",
        name => name,
    }
}

fn version(version: &str) -> &str {
    match version.trim() {
        "" => "0.1.0",
        version => version,
    }
}

fn count_steps(steps: &[crate::model::Step]) -> usize {
    steps
        .iter()
        .map(|step| {
            1 + match step {
                crate::model::Step::Condition {
                    then_branch,
                    else_branch,
                    ..
                } => count_steps(then_branch) + count_steps(else_branch),
                crate::model::Step::Random {
                    then_branch,
                    else_branch,
                    ..
                } => count_steps(then_branch) + count_steps(else_branch),
                _ => 0,
            }
        })
        .sum()
}
