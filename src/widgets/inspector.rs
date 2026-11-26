mod objects;
mod steps;

use eframe::egui::{
    self, vec2, Margin, RichText, Rounding, Sense, Stroke, Ui,
};

use crate::editor::{AddTarget, Editor, Selection};
use crate::theme::{display_family, with_alpha, AppTheme};
use crate::widgets::controls;

pub fn show(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(3.0, 14.0), Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    Rounding::same(1.5),
                    with_alpha(theme.accent_color(), 220),
                );
                ui.label(
                    RichText::new("ИНСПЕКТОР")
                        .family(display_family())
                        .size(12.0)
                        .color(theme.text_color()),
                );
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(8.0);

            match editor.selection.clone() {
                Selection::None => overview(ui, editor, theme),
                Selection::Step(path) => steps::show(ui, editor, theme, &path),
                Selection::Character(index) => objects::character(ui, editor, theme, index),
                Selection::Asset(index) => objects::asset(ui, editor, theme, index),
                Selection::MenuButton(index) => objects::menu_button(ui, editor, theme, index),
                Selection::SayWindow => objects::say_window(ui, editor, theme),
                Selection::QuickMenu => objects::quick_menu(ui, editor, theme),
                Selection::ProjectSettings => objects::project_settings(ui, editor, theme),
            }
        });
}

fn overview(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let step_count = count_steps(&editor.project.steps);
    if step_count == 0 {
        card(ui, theme, "Проект пуст, добавьте шаг", |ui| {
            ui.label(
                RichText::new("Начните с фона, затем добавьте персонажа и реплику.")
                    .size(10.2)
                    .color(theme.muted_color()),
            );
            if ui.button("+ Первый шаг").clicked() {
                editor.pending_add = Some(AddTarget::Root);
            }
        });
        ui.add_space(10.0);
    }

    ui.label(
        RichText::new("ОБЗОР")
            .size(10.0)
            .color(theme.muted_color())
            .strong(),
    );
    ui.add_space(4.0);
    egui::Grid::new("inspector_overview")
        .num_columns(2)
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            for (label, value) in [
                ("Шагов", step_count.to_string()),
                ("Ассетов", editor.project.assets.len().to_string()),
                ("Персонажей", editor.project.characters.len().to_string()),
                ("Кнопок меню", editor.project.gui.main_menu_buttons.len().to_string()),
            ] {
                ui.label(RichText::new(label).size(10.5).color(theme.muted_color()));
                ui.label(
                    RichText::new(value)
                        .size(11.5)
                        .color(theme.text_color()),
                );
                ui.end_row();
            }
        });

    ui.add_space(12.0);
    ui.label(
        RichText::new("БЫСТРЫЙ ДОСТУП")
            .size(10.0)
            .color(theme.muted_color())
            .strong(),
    );
    ui.add_space(4.0);
    if controls::sidebar_button(
        ui,
        "▤",
        "Окно диалогов",
        "SAY · позиция и оформление",
        theme,
        true,
    )
    .clicked()
    {
        editor.selection = Selection::SayWindow;
    }
    ui.add_space(4.0);
    if controls::sidebar_button(
        ui,
        "≡",
        "Quick menu",
        "Быстрые кнопки",
        theme,
        true,
    )
    .clicked()
    {
        editor.selection = Selection::QuickMenu;
    }
    ui.add_space(4.0);
    if controls::sidebar_button(
        ui,
        "⚙",
        "Свойства проекта",
        "Имя, версия, тема",
        theme,
        true,
    )
    .clicked()
    {
        editor.selection = Selection::ProjectSettings;
    }
    ui.add_space(4.0);
    if controls::sidebar_button(
        ui,
        "+",
        "Кнопка главного меню",
        "Добавить элемент на обложку",
        theme,
        true,
    )
    .clicked()
    {
        editor.add_menu_button();
    }

    ui.add_space(12.0);
    ui.label(
        RichText::new("Выберите элемент слева или на холсте.")
            .size(11.0)
            .color(theme.muted_color()),
    );
}

pub(super) fn card(
    ui: &mut Ui,
    theme: &AppTheme,
    title: &str,
    add: impl FnOnce(&mut Ui),
) {
    egui::Frame::none()
        .fill(theme.input_color())
        .rounding(Rounding::same(theme.button_radius + 1.0))
        .stroke(Stroke::new(1.0_f32, theme.border_color()))
        .inner_margin(Margin::symmetric(12.0, 11.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .family(display_family())
                    .size(13.0)
                    .color(theme.text_color()),
            );
            ui.add_space(4.0);
            add(ui);
        });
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
