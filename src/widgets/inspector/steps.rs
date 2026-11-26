use eframe::egui::{
    ComboBox, DragValue, RichText, Slider, TextEdit, Ui,
};

use crate::editor::{AddTarget, Editor, StepPath};
use crate::model::{AssetKind, ChoiceOption, CmpOp, Step, VarOp};
use crate::theme::{display_family, AppTheme};
use crate::widgets::controls;

use super::card;

pub(super) fn show(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme, path: &StepPath) {
    let Some(mut step) = editor.step_cloned(path) else {
        ui.label(
            RichText::new("Шаг не найден")
                .size(12.0)
                .color(theme.muted_color()),
        );
        editor.selection = crate::editor::Selection::None;
        return;
    };

    let type_label = step_label(&step);
    let backgrounds = asset_names(editor, AssetKind::Background);
    let sprites = asset_names(editor, AssetKind::Sprite);
    let audio = asset_names(editor, AssetKind::Audio);
    let characters = editor
        .project
        .characters
        .iter()
        .map(|character| (character.id.clone(), character.name.clone()))
        .collect::<Vec<_>>();

    ui.label(
        RichText::new(type_label)
            .family(display_family())
            .size(16.0)
            .color(theme.text_color()),
    );
    ui.label(
        RichText::new(path_label(path))
            .size(9.8)
            .color(theme.muted_color()),
    );
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);

    let mut changed = false;
    let mut delete = false;
    let mut open_add = None;

    match &mut step {
        Step::Background {
            asset,
            transition,
            duration,
        } => {
            changed |= asset_combo(ui, "step_bg_asset", asset, &backgrounds, "Фон", theme);
            changed |= transition_combo(ui, "step_bg_transition", transition);
            changed |= drag_f32(
                ui,
                "Длительность",
                duration,
                0.0..=10.0,
                0.05,
                " с",
                theme,
            );
            if backgrounds.is_empty() {
                hint(ui, "Сначала импортируйте фон в левой панели.", theme);
            }
        }
        Step::Sprite {
            asset,
            x,
            y,
            scale,
            zorder,
            transition,
        } => {
            changed |= asset_combo(ui, "step_sprite_asset", asset, &sprites, "Спрайт", theme);
            changed |= drag_f32(ui, "X", x, 0.0..=1920.0, 1.0, " px", theme);
            changed |= drag_f32(ui, "Y", y, 0.0..=1080.0, 1.0, " px", theme);
            changed |= drag_f32(ui, "Масштаб", scale, 0.05..=8.0, 0.01, "×", theme);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Z-order")
                        .size(10.5)
                        .color(theme.muted_color()),
                );
                let response = ui.add(DragValue::new(zorder).range(-999..=999).speed(1.0));
                changed |= response.changed();
            });
            changed |= transition_combo(ui, "step_sprite_transition", transition);
            if sprites.is_empty() {
                hint(ui, "Сначала импортируйте спрайт в левой панели.", theme);
            }
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if ui.small_button("Центр по X").clicked() {
                    *x = 960.0;
                    changed = true;
                }
                if ui.small_button("Низ").clicked() {
                    *y = 760.0;
                    changed = true;
                }
            });
        }
        Step::Say {
            character_id,
            text,
        } => {
            changed |= character_combo(ui, character_id, &characters, theme);
            ui.add_space(4.0);
            ui.label(
                RichText::new("Текст реплики")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            let response = ui.add(
                TextEdit::multiline(text)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY),
            );
            changed |= response.changed();
            hint(
                ui,
                "Поддерживаются теги Ren'Py: {w}, {i}, {b}; кавычки экранируются автоматически.",
                theme,
            );
        }
        Step::Choice { prompt, options } => {
            ui.label(
                RichText::new("Вопрос")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            changed |= ui
                .add(
                    TextEdit::multiline(prompt)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                )
                .changed();

            ui.add_space(8.0);
            let mut remove_option = None;
            let can_remove = options.len() > 2;
            for (index, option) in options.iter_mut().enumerate() {
                card(ui, theme, &format!("Вариант {}", index + 1), |ui| {
                    changed |= ui
                        .add(
                            TextEdit::singleline(&mut option.text)
                                .desired_width(f32::INFINITY),
                        )
                        .changed();

                    let mut has_var = option.set_var.is_some();
                    if ui.checkbox(&mut has_var, "Задать переменную").changed() {
                        option.set_var = has_var.then(|| ("flag".to_owned(), 1));
                        changed = true;
                    }
                    if let Some((name, value)) = option.set_var.as_mut() {
                        ui.horizontal(|ui| {
                            changed |= ui
                                .add(TextEdit::singleline(name).desired_width(110.0))
                                .changed();
                            changed |= ui
                                .add(DragValue::new(value).speed(1.0))
                                .changed();
                        });
                    }

                    if can_remove && ui.small_button("Удалить вариант").clicked() {
                        remove_option = Some(index);
                    }
                });
                ui.add_space(4.0);
            }

            if let Some(index) = remove_option {
                options.remove(index);
                changed = true;
            }
            if options.len() < 4 && ui.button("+ Вариант").clicked() {
                options.push(ChoiceOption {
                    text: format!("Вариант {}", options.len() + 1),
                    set_var: None,
                });
                changed = true;
            }
            ui.add_space(4.0);
            hint(ui, "Допустимо от 2 до 4 вариантов.", theme);
        }
        Step::Variable { name, op, value } => {
            ui.label(
                RichText::new("Имя переменной")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            changed |= ui
                .add(TextEdit::singleline(name).desired_width(f32::INFINITY))
                .changed();
            changed |= var_op_combo(ui, op);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Значение")
                        .size(10.5)
                        .color(theme.muted_color()),
                );
                changed |= ui
                    .add(DragValue::new(value).speed(1.0))
                    .changed();
            });
        }
        Step::Condition {
            var,
            cmp,
            value,
            then_branch,
            else_branch,
        } => {
            ui.label(
                RichText::new("Переменная")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            changed |= ui
                .add(TextEdit::singleline(var).desired_width(f32::INFINITY))
                .changed();
            changed |= cmp_combo(ui, cmp);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Значение")
                        .size(10.5)
                        .color(theme.muted_color()),
                );
                changed |= ui
                    .add(DragValue::new(value).speed(1.0))
                    .changed();
            });
            ui.add_space(6.0);
            branch_summary(ui, "then", then_branch.len(), theme);
            branch_summary(ui, "else", else_branch.len(), theme);
            ui.horizontal(|ui| {
                if ui.small_button("+ шаг в then").clicked() {
                    open_add = Some(AddTarget::Then(path.clone()));
                }
                if ui.small_button("+ шаг в else").clicked() {
                    open_add = Some(AddTarget::Else(path.clone()));
                }
            });
        }
        Step::Random {
            chance,
            then_branch,
            else_branch,
        } => {
            changed |= ui
                .add(Slider::new(chance, 1..=100).text("Шанс").suffix("%"))
                .changed();
            ui.add_space(6.0);
            branch_summary(ui, "then", then_branch.len(), theme);
            branch_summary(ui, "else", else_branch.len(), theme);
            ui.horizontal(|ui| {
                if ui.small_button("+ шаг в then").clicked() {
                    open_add = Some(AddTarget::Then(path.clone()));
                }
                if ui.small_button("+ шаг в else").clicked() {
                    open_add = Some(AddTarget::Else(path.clone()));
                }
            });
        }
        Step::Screamer { effect } => {
            ui.label(
                RichText::new("Эффект")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            ComboBox::from_id_salt("step_screamer_effect")
                .selected_text(effect.as_str())
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(effect, "hpunch".to_owned(), "hpunch")
                        .changed();
                    changed |= ui
                        .selectable_value(effect, "vpunch".to_owned(), "vpunch")
                        .changed();
                });
        }
        Step::Music { asset, looped } => {
            changed |= asset_combo(ui, "step_music_asset", asset, &audio, "Аудио", theme);
            changed |= ui.checkbox(looped, "Зациклить").changed();
            if audio.is_empty() {
                hint(ui, "Сначала импортируйте аудио в левой панели.", theme);
            }
        }
        Step::StopMusic => {
            hint(
                ui,
                "На этом шаге музыка остановится. Поставьте его на нужном слайде сценария.",
                theme,
            );
        }
        Step::Raw { code } => {
            ui.label(
                RichText::new("Код Ren'Py")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            changed |= ui
                .add(
                    TextEdit::multiline(code)
                        .code_editor()
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                )
                .changed();
            hint(
                ui,
                "Вставляется как есть. Вложенные отступы сохраняются относительно блока.",
                theme,
            );
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    if controls::danger_button(ui, "Удалить шаг", theme).clicked() {
        delete = true;
    }

    if delete {
        editor.delete_step(path);
        return;
    }
    if changed {
        editor.set_step(path, step);
    }
    if let Some(target) = open_add {
        editor.pending_add = Some(target);
    }
}

fn asset_names(editor: &Editor, kind: AssetKind) -> Vec<String> {
    editor
        .project
        .assets
        .iter()
        .filter(|asset| asset.kind == kind)
        .map(|asset| asset.name.clone())
        .collect()
}

fn asset_combo(
    ui: &mut Ui,
    id: &str,
    current: &mut String,
    names: &[String],
    label: &str,
    theme: &AppTheme,
) -> bool {
    ui.label(
        RichText::new(label)
            .size(10.5)
            .color(theme.muted_color()),
    );
    let mut changed = false;
    let selected = if current.is_empty() {
        "(не выбран)".to_owned()
    } else {
        current.clone()
    };
    ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_empty(), "(не выбран)").clicked() {
                current.clear();
                changed = true;
            }
            for name in names {
                if ui
                    .selectable_value(current, name.clone(), name.as_str())
                    .changed()
                {
                    changed = true;
                }
            }
        });
    changed
}

fn character_combo(
    ui: &mut Ui,
    current: &mut String,
    characters: &[(String, String)],
    theme: &AppTheme,
) -> bool {
    ui.label(
        RichText::new("Персонаж")
            .size(10.5)
            .color(theme.muted_color()),
    );
    let mut changed = false;
    let selected = if current.is_empty() {
        "Рассказчик".to_owned()
    } else {
        characters
            .iter()
            .find(|(id, _)| id == current)
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| current.clone())
    };
    ComboBox::from_id_salt("step_say_character")
        .selected_text(selected)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_empty(), "Рассказчик").clicked() {
                current.clear();
                changed = true;
            }
            for (id, name) in characters {
                if ui
                    .selectable_value(current, id.clone(), name.as_str())
                    .changed()
                {
                    changed = true;
                }
            }
        });
    changed
}

fn transition_combo(ui: &mut Ui, id: &str, current: &mut String) -> bool {
    ui.label(
        RichText::new("Переход")
            .size(10.5)
            .color(ui.visuals().weak_text_color()),
    );
    let mut changed = false;
    let selected = match current.as_str() {
        "" | "None" => "Без перехода",
        other => other,
    };
    ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (label, value) in [
                ("Без перехода", ""),
                ("Dissolve", "Dissolve"),
                ("Fade", "Fade"),
                ("linear", "linear"),
            ] {
                if ui
                    .selectable_value(current, value.to_owned(), label)
                    .changed()
                {
                    changed = true;
                }
            }
        });
    changed
}

fn var_op_combo(ui: &mut Ui, op: &mut VarOp) -> bool {
    let mut changed = false;
    ComboBox::from_id_salt("step_var_op")
        .selected_text(match op {
            VarOp::Set => "Set",
            VarOp::Add => "Add",
            VarOp::Sub => "Sub",
        })
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            changed |= ui.selectable_value(op, VarOp::Set, "Set").changed();
            changed |= ui.selectable_value(op, VarOp::Add, "Add").changed();
            changed |= ui.selectable_value(op, VarOp::Sub, "Sub").changed();
        });
    changed
}

fn cmp_combo(ui: &mut Ui, cmp: &mut CmpOp) -> bool {
    let mut changed = false;
    ComboBox::from_id_salt("step_cmp_op")
        .selected_text(match cmp {
            CmpOp::Eq => "==",
            CmpOp::Ne => "!=",
            CmpOp::Lt => "<",
            CmpOp::Le => "<=",
            CmpOp::Gt => ">",
            CmpOp::Ge => ">=",
        })
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            changed |= ui.selectable_value(cmp, CmpOp::Eq, "==").changed();
            changed |= ui.selectable_value(cmp, CmpOp::Ne, "!=").changed();
            changed |= ui.selectable_value(cmp, CmpOp::Lt, "<").changed();
            changed |= ui.selectable_value(cmp, CmpOp::Le, "<=").changed();
            changed |= ui.selectable_value(cmp, CmpOp::Gt, ">").changed();
            changed |= ui.selectable_value(cmp, CmpOp::Ge, ">=").changed();
        });
    changed
}

fn drag_f32(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
    suffix: &str,
    theme: &AppTheme,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(10.5)
                .color(theme.muted_color()),
        );
        ui.add(
            DragValue::new(value)
                .range(range)
                .speed(speed)
                .suffix(suffix),
        )
        .changed()
    })
    .inner
}

fn branch_summary(ui: &mut Ui, label: &str, count: usize, theme: &AppTheme) {
    ui.label(
        RichText::new(format!("{label}: {count} шагов"))
            .size(10.0)
            .color(theme.muted_color()),
    );
}

fn hint(ui: &mut Ui, text: &str, theme: &AppTheme) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).size(9.8).color(theme.muted_color()));
}

fn step_label(step: &Step) -> &'static str {
    match step {
        Step::Background { .. } => "Фон",
        Step::Sprite { .. } => "Спрайт",
        Step::Say { .. } => "Реплика",
        Step::Choice { .. } => "Выбор",
        Step::Variable { .. } => "Переменная",
        Step::Condition { .. } => "Условие",
        Step::Random { .. } => "Случайность",
        Step::Screamer { .. } => "Скример",
        Step::Music { .. } => "Музыка",
        Step::StopMusic => "Стоп музыка",
        Step::Raw { .. } => "Код Ren'Py",
    }
}

fn path_label(path: &StepPath) -> String {
    path.0
        .iter()
        .map(|segment| {
            let branch = match segment.branch {
                crate::editor::Branch::Root => String::new(),
                crate::editor::Branch::Then => "then ".to_owned(),
                crate::editor::Branch::Else => "else ".to_owned(),
            };
            format!("{branch}#{}", segment.index + 1)
        })
        .collect::<Vec<_>>()
        .join(" → ")
}
