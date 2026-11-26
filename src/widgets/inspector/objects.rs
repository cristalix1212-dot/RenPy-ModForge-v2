use eframe::egui::{
    self, vec2, ComboBox, DragValue, RichText, Sense, TextEdit, Ui,
};

use crate::editor::Editor;
use crate::model::{AssetKind, QuickMenuStyle, SayWindowStyle};
use crate::theme::{display_family, with_alpha, AppTheme};
use crate::widgets::controls;

pub(super) fn character(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme, index: usize) {
    let Some(mut value) = editor.project.characters.get(index).cloned() else {
        editor.selection = crate::editor::Selection::None;
        return;
    };
    let sprite_names = editor
        .project
        .assets
        .iter()
        .filter(|asset| asset.kind == AssetKind::Sprite)
        .map(|asset| asset.name.clone())
        .collect::<Vec<_>>();

    heading(ui, "Персонаж", theme);
    ui.label(
        RichText::new(format!("ID: {}", value.id))
            .size(9.8)
            .color(theme.muted_color()),
    );
    ui.add_space(8.0);

    let mut changed = false;
    changed |= labeled_text(ui, "Отображаемое имя", &mut value.name, theme);
    changed |= labeled_text(ui, "ID для Ren'Py", &mut value.id, theme);
    changed |= color_field(ui, "Цвет реплик", &mut value.color, theme);

    ui.add_space(8.0);
    ui.label(
        RichText::new("СПРАЙТЫ")
            .size(9.8)
            .color(theme.muted_color())
            .strong(),
    );
    if sprite_names.is_empty() {
        hint(ui, "Импортируйте спрайты в левой панели.", theme);
    }
    for name in &sprite_names {
        let mut checked = value.sprites.iter().any(|sprite| sprite == name);
        if ui
            .checkbox(&mut checked, RichText::new(name).size(10.5))
            .changed()
        {
            if checked {
                if !value.sprites.iter().any(|sprite| sprite == name) {
                    value.sprites.push(name.clone());
                }
            } else {
                value.sprites.retain(|sprite| sprite != name);
            }
            changed = true;
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if controls::danger_button(ui, "Удалить персонажа", theme).clicked() {
        editor.remove_character(index);
        return;
    }
    if changed {
        editor.project.characters[index] = value;
    }
}

pub(super) fn asset(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme, index: usize) {
    let Some(mut value) = editor.project.assets.get(index).cloned() else {
        editor.selection = crate::editor::Selection::None;
        return;
    };
    let source = editor
        .asset_source(index)
        .map(|path| path.display().to_string())
        .or_else(|| {
            let path = std::path::PathBuf::from(&value.path);
            path.exists().then(|| path.display().to_string())
        });

    heading(ui, "Ассет", theme);
    ui.label(
        RichText::new(format!("Индекс: {index}"))
            .size(9.8)
            .color(theme.muted_color()),
    );
    ui.add_space(8.0);

    let mut changed = false;
    changed |= labeled_text(ui, "Имя", &mut value.name, theme);
    changed |= asset_kind_combo(ui, &mut value.kind, theme);
    ui.label(
        RichText::new("Путь внутри game/")
            .size(10.5)
            .color(theme.muted_color()),
    );
    ui.add(
        TextEdit::singleline(&mut value.path)
            .desired_width(f32::INFINITY)
            .interactive(false),
    );
    if let Some(source) = source {
        ui.label(
            RichText::new(format!("Источник: {source}"))
                .size(9.5)
                .color(theme.muted_color()),
        );
    } else {
        hint(ui, "Источник не выбран; предпросмотр недоступен.", theme);
    }

    ui.add_space(8.0);
    if matches!(value.kind, AssetKind::Background | AssetKind::Sprite) {
        if let Some(texture) = editor.asset_texture(ui.ctx(), index) {
            let size = texture.size_vec2();
            let scale = (ui.available_width() / size.x).min(140.0 / size.y).min(1.0);
            let display = vec2(size.x * scale, size.y * scale);
            ui.image((texture.id(), display));
            ui.label(
                RichText::new(format!("{} × {} px", size.x as u32, size.y as u32))
                    .size(9.5)
                    .color(theme.muted_color()),
            );
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if controls::danger_button(ui, "Удалить ассет", theme).clicked() {
        editor.remove_asset(index);
        return;
    }
    if changed {
        editor.project.assets[index] = value;
    }
}

pub(super) fn menu_button(
    ui: &mut Ui,
    editor: &mut Editor,
    theme: &AppTheme,
    index: usize,
) {
    let Some(mut value) = editor
        .project
        .gui
        .main_menu_buttons
        .get(index)
        .cloned()
    else {
        editor.selection = crate::editor::Selection::None;
        return;
    };

    heading(ui, "Кнопка главного меню", theme);
    ui.label(
        RichText::new(format!("Позиция в списке: {}", index + 1))
            .size(9.8)
            .color(theme.muted_color()),
    );
    ui.add_space(8.0);

    let mut changed = false;
    changed |= labeled_text(ui, "Подпись", &mut value.label, theme);
    ui.label(
        RichText::new("Действие")
            .size(10.5)
            .color(theme.muted_color()),
    );
    ui.horizontal_wrapped(|ui| {
        for action in ["Start", "Load", "Prefs", "Quit"] {
            if ui.small_button(action).clicked() {
                value.action = action.to_owned();
                changed = true;
            }
        }
    });
    changed |= ui
        .add(
            TextEdit::singleline(&mut value.action)
                .desired_width(f32::INFINITY),
        )
        .changed();
    hint(
        ui,
        "Для произвольного действия будет сгенерирован ShowMenu(«имя»).",
        theme,
    );

    ui.add_space(6.0);
    changed |= drag_f32(ui, "X", &mut value.x, 0.0..=1920.0, 1.0, theme);
    changed |= drag_f32(ui, "Y", &mut value.y, 0.0..=1080.0, 1.0, theme);
    changed |= drag_f32(ui, "Ширина", &mut value.w, 20.0..=1920.0, 1.0, theme);
    changed |= drag_f32(ui, "Высота", &mut value.h, 20.0..=1080.0, 1.0, theme);
    changed |= color_field(ui, "Цвет и прозрачность", &mut value.color, theme);

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if controls::danger_button(ui, "Удалить кнопку", theme).clicked() {
        editor.remove_menu_button(index);
        return;
    }
    if changed {
        editor.project.gui.main_menu_buttons[index] = value;
    }
}

pub(super) fn say_window(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut value = editor.project.gui.say_window.clone();
    heading(ui, "Окно диалогов", theme);
    ui.add_space(8.0);

    let mut changed = false;
    changed |= drag_f32(ui, "X", &mut value.x, 0.0..=1920.0, 1.0, theme);
    changed |= drag_f32(ui, "Y", &mut value.y, 0.0..=1080.0, 1.0, theme);
    changed |= drag_f32(ui, "Ширина", &mut value.w, 80.0..=1920.0, 1.0, theme);
    changed |= drag_f32(ui, "Высота", &mut value.h, 40.0..=1080.0, 1.0, theme);
    changed |= color_field(ui, "Фон окна", &mut value.color, theme);
    changed |= color_field(ui, "Цвет текста", &mut value.text_color, theme);
    changed |= drag_f32(
        ui,
        "Кегль",
        &mut value.font_size,
        8.0..=64.0,
        1.0,
        theme,
    );

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if ui.button("Сбросить оформление").clicked() {
        value = SayWindowStyle::default();
        changed = true;
    }
    if changed {
        editor.project.gui.say_window = value;
    }
}

pub(super) fn quick_menu(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut value = editor.project.gui.quick_menu.clone();
    heading(ui, "Quick menu", theme);
    ui.add_space(8.0);

    let mut changed = false;
    changed |= ui.checkbox(&mut value.enabled, "Показывать quick menu").changed();
    changed |= drag_f32(ui, "X", &mut value.x, 0.0..=1920.0, 1.0, theme);
    changed |= drag_f32(ui, "Y", &mut value.y, 0.0..=1080.0, 1.0, theme);
    hint(
        ui,
        "Положение задаётся в координатах холста 1920×1080.",
        theme,
    );

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if ui.button("Сбросить положение").clicked() {
        value = QuickMenuStyle::default();
        changed = true;
    }
    if changed {
        editor.project.gui.quick_menu = value;
    }
}

pub(super) fn project_settings(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    heading(ui, "Свойства проекта", theme);
    ui.add_space(8.0);

    labeled_text(ui, "Название", &mut editor.project.name, theme);
    labeled_text(ui, "Версия", &mut editor.project.version, theme);

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        RichText::new("ТЕМА ПРОЕКТА")
            .size(9.8)
            .color(theme.muted_color())
            .strong(),
    );
    ui.add_space(3.0);
    let project_theme = &editor.project.theme;
    ui.horizontal(|ui| {
        for color in [
            project_theme.canvas_bg,
            project_theme.panel_bg,
            project_theme.button_bg,
            project_theme.accent,
            project_theme.text,
        ] {
            let (rect, _) = ui.allocate_exact_size(vec2(34.0, 24.0), Sense::hover());
            ui.painter().rect_filled(
                rect,
                theme.button_radius.min(4.0),
                AppTheme::rgba(color),
            );
            ui.painter().rect_stroke(
                rect,
                theme.button_radius.min(4.0),
                egui::Stroke::new(1.0_f32, with_alpha(theme.text_color(), 30)),
            );
        }
    });
    let preset = project_theme
        .preset_name()
        .unwrap_or("Пользовательская");
    ui.label(
        RichText::new(preset)
            .size(10.5)
            .color(theme.text_color()),
    );
    hint(
        ui,
        "Тема проекта применяется из окна «🎨 Тема». При сохранении проекта туда попадёт активная тема.",
        theme,
    );

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        RichText::new(format!(
            "{} шагов · {} ассетов · {} персонажей",
            count_steps(&editor.project.steps),
            editor.project.assets.len(),
            editor.project.characters.len()
        ))
        .size(10.0)
        .color(theme.muted_color()),
    );
}

fn heading(ui: &mut Ui, text: &str, theme: &AppTheme) {
    ui.label(
        RichText::new(text)
            .family(display_family())
            .size(16.0)
            .color(theme.text_color()),
    );
}

fn labeled_text(ui: &mut Ui, label: &str, value: &mut String, theme: &AppTheme) -> bool {
    ui.label(
        RichText::new(label)
            .size(10.5)
            .color(theme.muted_color()),
    );
    ui.add(TextEdit::singleline(value).desired_width(f32::INFINITY))
        .changed()
}

fn drag_f32(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
    theme: &AppTheme,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(10.5)
                .color(theme.muted_color()),
        );
        ui.add(DragValue::new(value).range(range).speed(speed))
            .changed()
    })
    .inner
}

fn color_field(ui: &mut Ui, label: &str, value: &mut [u8; 4], theme: &AppTheme) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(10.5)
                .color(theme.muted_color()),
        );
        let mut color = AppTheme::rgba(*value);
        let response = ui.color_edit_button_srgba(&mut color);
        let changed = response.changed();
        if changed {
            *value = [color.r(), color.g(), color.b(), color.a()];
        }
        ui.label(
            RichText::new(format!(
                "#{:02X}{:02X}{:02X} · {}%",
                value[0],
                value[1],
                value[2],
                (value[3] as f32 / 255.0 * 100.0).round() as u8
            ))
            .size(9.2)
            .color(theme.muted_color()),
        );
        changed
    })
    .inner
}

fn asset_kind_combo(ui: &mut Ui, kind: &mut AssetKind, theme: &AppTheme) -> bool {
    ui.label(
        RichText::new("Тип")
            .size(10.5)
            .color(theme.muted_color()),
    );
    let mut changed = false;
    ComboBox::from_id_salt("asset_kind")
        .selected_text(kind_label(kind))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(kind, AssetKind::Background, "Фон")
                .changed();
            changed |= ui
                .selectable_value(kind, AssetKind::Sprite, "Спрайт")
                .changed();
            changed |= ui
                .selectable_value(kind, AssetKind::Audio, "Аудио")
                .changed();
            changed |= ui
                .selectable_value(kind, AssetKind::Font, "Шрифт")
                .changed();
        });
    changed
}

fn kind_label(kind: &AssetKind) -> &'static str {
    match kind {
        AssetKind::Background => "Фон",
        AssetKind::Sprite => "Спрайт",
        AssetKind::Audio => "Аудио",
        AssetKind::Font => "Шрифт",
    }
}

fn hint(ui: &mut Ui, text: &str, theme: &AppTheme) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).size(9.6).color(theme.muted_color()));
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
