use eframe::egui::{
    self, vec2, Margin, RichText, Rounding, ScrollArea, Stroke, TextEdit, Ui,
};

use crate::editor::{CodeTab, Editor};
use crate::generator;
use crate::theme::{display_family, AppTheme};

pub(super) fn show(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let files = generator::generate(&editor.project);

    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(3.0, 13.0), egui::Sense::hover());
        ui.painter().rect_filled(
            rect,
            Rounding::same(1.5),
            theme.accent_color(),
        );
        ui.label(
            RichText::new("СГЕНЕРИРОВАННЫЙ КОД")
                .family(display_family())
                .size(12.0)
                .color(theme.text_color()),
        );
    });
    ui.add_space(6.0);

    ui.horizontal_wrapped(|ui| {
        for tab in CodeTab::ALL {
            let selected = editor.code_tab == tab;
            let fill = if selected {
                theme.accent_color()
            } else {
                theme.input_color()
            };
            let color = if selected {
                theme.text_on_accent()
            } else {
                theme.muted_color()
            };
            let button = egui::Button::new(RichText::new(tab.label()).size(11.0).color(color))
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, theme.border_color()))
                .rounding(Rounding::same(theme.button_radius))
                .min_size(vec2(0.0, 27.0));
            if ui.add(button).clicked() {
                editor.code_tab = tab;
            }
        }
    });
    ui.add_space(6.0);

    let code = match editor.code_tab {
        CodeTab::Script => &files.script_rpy,
        CodeTab::Screens => &files.screens_rpy,
        CodeTab::Gui => &files.gui_rpy,
        CodeTab::Options => &files.options_rpy,
    };
    let mut text = code.clone();
    let line_count = code.lines().count();
    let byte_count = code.len();

    egui::Frame::none()
        .fill(theme.input_color())
        .rounding(Rounding::same(theme.button_radius))
        .stroke(Stroke::new(1.0_f32, theme.border_color()))
        .inner_margin(Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let height = ui.available_height().max(120.0);
            ScrollArea::both()
                .auto_shrink([false, false])
                .max_height(height)
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut text)
                            .code_editor()
                            .interactive(false)
                            .desired_width(f32::INFINITY),
                    );
                });
        });

    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "{} · {line_count} строк · {} байт",
            editor.code_tab.label(),
            byte_count
        ))
        .size(9.8)
        .color(theme.muted_color()),
    );
}
