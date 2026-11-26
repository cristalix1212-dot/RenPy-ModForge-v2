mod steps;

use eframe::egui::{
    self, vec2, Margin, RichText, Rounding, Stroke, Ui,
};

use crate::editor::{Editor, Selection};
use crate::model::AssetKind;
use crate::theme::{display_family, AppTheme};
use crate::widgets::controls;

pub fn show(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(2.0);
            ui.label(
                RichText::new("ПРОЕКТ")
                    .size(10.0)
                    .color(theme.muted_color())
                    .strong(),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(short(editor.project_name(), 28))
                    .family(display_family())
                    .size(18.0)
                    .color(theme.text_color()),
            );
            ui.label(
                RichText::new(format!(
                    "{} шагов · {} ассетов · {} персонажей",
                    steps::count_steps(&editor.project.steps),
                    editor.project.assets.len(),
                    editor.project.characters.len()
                ))
                .size(10.0)
                .color(theme.muted_color()),
            );
            ui.add_space(7.0);
            ui.separator();
            ui.add_space(4.0);

            assets_section(ui, editor, theme);
            ui.add_space(3.0);
            characters_section(ui, editor, theme);
            ui.add_space(3.0);
            steps::show(ui, editor, theme);
            ui.add_space(3.0);
            interface_section(ui, editor, theme);

            ui.add_space(12.0);
            if let Some(status) = editor.status.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(status)
                            .size(9.8)
                            .color(theme.muted_color()),
                    );
                    if ui.small_button("×").clicked() {
                        editor.status = None;
                    }
                });
            }
            ui.label(
                RichText::new("RenPy ModForge · 0.1.0")
                    .size(10.0)
                    .color(theme.muted_color()),
            );
        });

    if editor.is_importing() {
        ui.ctx().request_repaint();
    }
}

fn assets_section(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut import_kind = None;
    let mut remove_asset = None;
    let mut select_asset = None;

    egui::CollapsingHeader::new(
        RichText::new("Ассеты")
            .family(display_family())
            .size(13.0)
            .color(theme.text_color()),
    )
    .id_salt("assets_section")
    .default_open(true)
    .show(ui, |ui| {
        if controls::sidebar_button(
            ui,
            "▣",
            "Загрузить фон",
            "PNG · JPG · WEBP",
            theme,
            true,
        )
        .clicked()
        {
            import_kind = Some(AssetKind::Background);
        }
        ui.add_space(4.0);
        if controls::sidebar_button(
            ui,
            "◧",
            "Загрузить спрайт",
            "PNG с прозрачностью",
            theme,
            true,
        )
        .clicked()
        {
            import_kind = Some(AssetKind::Sprite);
        }
        ui.add_space(4.0);
        if controls::sidebar_button(
            ui,
            "♪",
            "Загрузить звук",
            "OGG · MP3 · WAV · FLAC",
            theme,
            true,
        )
        .clicked()
        {
            import_kind = Some(AssetKind::Audio);
        }
        ui.add_space(4.0);
        if controls::sidebar_button(
            ui,
            "Ag",
            "Загрузить шрифт",
            "TTF · OTF",
            theme,
            true,
        )
        .clicked()
        {
            import_kind = Some(AssetKind::Font);
        }

        if editor.is_importing() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new("Системный диалог открыт…")
                        .size(10.0)
                        .color(theme.muted_color()),
                );
            });
        }

        for (label, kind) in [
            ("Фоны", AssetKind::Background),
            ("Спрайты", AssetKind::Sprite),
            ("Аудио", AssetKind::Audio),
            ("Шрифты", AssetKind::Font),
        ] {
            ui.add_space(3.0);
            ui.label(
                RichText::new(label)
                    .size(9.5)
                    .color(theme.muted_color())
                    .strong(),
            );
            let mut count = 0;
            for (index, asset) in editor.project.assets.iter().enumerate() {
                if asset.kind != kind {
                    continue;
                }
                count += 1;
                let selected = editor.selection == Selection::Asset(index);
                ui.horizontal(|ui| {
                    let response = ui.selectable_label(
                        selected,
                        RichText::new(short(&asset.name, 24)).size(10.8),
                    );
                    if response.clicked() {
                        select_asset = Some(index);
                    }
                    if ui.small_button("×").clicked() {
                        remove_asset = Some(index);
                    }
                });
            }
            if count == 0 {
                ui.label(
                    RichText::new("—")
                        .size(10.0)
                        .color(theme.muted_color()),
                );
            }
        }
    });

    if let Some(kind) = import_kind {
        let ctx = ui.ctx().clone();
        editor.start_import(&ctx, kind);
    }
    if let Some(index) = select_asset {
        editor.selection = Selection::Asset(index);
    }
    if let Some(index) = remove_asset {
        editor.remove_asset(index);
    }
}

fn characters_section(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut add = false;
    let mut select = None;
    let mut remove = None;

    egui::CollapsingHeader::new(
        RichText::new("Персонажи")
            .family(display_family())
            .size(13.0)
            .color(theme.text_color()),
    )
    .id_salt("characters_section")
    .default_open(true)
    .show(ui, |ui| {
        if editor.project.characters.is_empty() {
            empty_hint(
                ui,
                "Персонажей пока нет",
                "Добавьте героя с именем и цветом реплик.",
                theme,
            );
        }
        for (index, character) in editor.project.characters.iter().enumerate() {
            let selected = editor.selection == Selection::Character(index);
            ui.horizontal(|ui| {
                let color = AppTheme::rgba(character.color);
                let (rect, _) =
                    ui.allocate_exact_size(vec2(8.0, 16.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, Rounding::same(2.0), color);
                if ui
                    .selectable_label(
                        selected,
                        RichText::new(format!(
                            "{} · {}",
                            short(&character.name, 16),
                            short(&character.id, 10)
                        ))
                        .size(10.8),
                    )
                    .clicked()
                {
                    select = Some(index);
                }
                if ui.small_button("×").clicked() {
                    remove = Some(index);
                }
            });
        }
        ui.add_space(4.0);
        if controls::sidebar_button(
            ui,
            "P",
            "Добавить персонажа",
            "Имя, цвет реплик, спрайты",
            theme,
            true,
        )
        .clicked()
        {
            add = true;
        }
    });

    if add {
        editor.add_character();
    }
    if let Some(index) = select {
        editor.selection = Selection::Character(index);
    }
    if let Some(index) = remove {
        editor.remove_character(index);
    }
}

fn interface_section(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut select = None;
    let mut add_button = false;
    let mut remove_button = None;

    egui::CollapsingHeader::new(
        RichText::new("Интерфейс Ren'Py")
            .family(display_family())
            .size(13.0)
            .color(theme.text_color()),
    )
    .id_salt("interface_section")
    .default_open(false)
    .show(ui, |ui| {
        if ui
            .selectable_label(
                editor.selection == Selection::SayWindow,
                RichText::new("Окно диалогов").size(10.8),
            )
            .clicked()
        {
            select = Some(Selection::SayWindow);
        }
        if ui
            .selectable_label(
                editor.selection == Selection::QuickMenu,
                RichText::new("Quick menu").size(10.8),
            )
            .clicked()
        {
            select = Some(Selection::QuickMenu);
        }
        if ui
            .selectable_label(
                editor.selection == Selection::ProjectSettings,
                RichText::new("Свойства проекта").size(10.8),
            )
            .clicked()
        {
            select = Some(Selection::ProjectSettings);
        }

        ui.add_space(4.0);
        ui.label(
            RichText::new("КНОПКИ ГЛАВНОГО МЕНЮ")
                .size(9.2)
                .color(theme.muted_color())
                .strong(),
        );
        for (index, button) in editor.project.gui.main_menu_buttons.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        editor.selection == Selection::MenuButton(index),
                        RichText::new(short(&button.label, 24)).size(10.5),
                    )
                    .clicked()
                {
                    select = Some(Selection::MenuButton(index));
                }
                if ui.small_button("×").clicked() {
                    remove_button = Some(index);
                }
            });
        }
        if ui.button("+ Кнопка меню").clicked() {
            add_button = true;
        }
    });

    if let Some(selection) = select {
        editor.selection = selection;
    }
    if add_button {
        editor.add_menu_button();
    }
    if let Some(index) = remove_button {
        editor.remove_menu_button(index);
    }
}

pub(super) fn empty_hint(ui: &mut Ui, title: &str, hint: &str, theme: &AppTheme) {
    egui::Frame::none()
        .fill(theme.input_color())
        .rounding(Rounding::same(theme.button_radius))
        .stroke(Stroke::new(1.0_f32, theme.border_color()))
        .inner_margin(Margin::symmetric(10.0, 9.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(10.8).color(theme.text_color()));
            ui.add_space(2.0);
            ui.label(RichText::new(hint).size(9.8).color(theme.muted_color()));
        });
}

pub(super) fn short(value: &str, limit: usize) -> String {
    let mut result = value.chars().take(limit).collect::<String>();
    if value.chars().count() > limit {
        result.push('…');
    }
    result
}
