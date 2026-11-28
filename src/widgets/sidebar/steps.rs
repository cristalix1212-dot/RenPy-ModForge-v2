use eframe::egui::{self, RichText, Ui};

use crate::editor::{step_summary, AddTarget, Branch, Editor, Selection, StepKind, StepPath};
use crate::model::Step;
use crate::theme::{display_family, AppTheme};
use crate::widgets::controls;

use super::{empty_hint, short};

pub(super) fn show(ui: &mut Ui, editor: &mut Editor, theme: &AppTheme) {
    let mut add_root = false;
    let mut quick_add = None;
    let mut select_step = None;
    let mut move_step = None;
    let mut delete_step = None;
    let mut add_branch = None;
    let mut rows = Vec::new();
    flatten_steps(
        &editor.project.steps,
        None,
        Branch::Root,
        0,
        None,
        &mut rows,
    );

    egui::CollapsingHeader::new(
        RichText::new("Ветки / Лента шагов")
            .family(display_family())
            .size(13.0)
            .color(theme.text_color()),
    )
    .id_salt("steps_section")
    .default_open(true)
    .show(ui, |ui| {
        ui.label(
            RichText::new(format!(
                "Сценарий · {} шагов",
                count_steps(&editor.project.steps)
            ))
            .size(10.0)
            .color(theme.muted_color()),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("ДОБАВИТЬ ШАГ")
                .size(9.0)
                .color(theme.muted_color())
                .strong(),
        );
        ui.add_space(4.0);

        let pair_width = (ui.available_width() - 6.0) / 2.0;
        for pair in [
            [("T", "Текст", StepKind::Say), ("</>", "Код", StepKind::Raw)],
            [
                ("▣", "Фон", StepKind::Background),
                ("◧", "Спрайт", StepKind::Sprite),
            ],
            [
                ("◇", "Выбор", StepKind::Choice),
                ("IF", "Условие", StepKind::Condition),
            ],
            [
                ("x=", "Переменная", StepKind::Variable),
                ("♪", "Музыка", StepKind::Music),
            ],
            [
                ("!!", "Скример", StepKind::Screamer),
                ("1/2", "Случайность", StepKind::Random),
            ],
        ] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if controls::step_button(ui, pair[0].0, pair[0].1, theme, pair_width).clicked() {
                    quick_add = Some(pair[0].2);
                }
                if controls::step_button(ui, pair[1].0, pair[1].1, theme, pair_width).clicked() {
                    quick_add = Some(pair[1].2);
                }
            });
            ui.add_space(4.0);
        }

        if controls::step_button(
            ui,
            "■",
            "Стоп музыки · на этом слайде",
            theme,
            ui.available_width(),
        )
        .clicked()
        {
            quick_add = Some(StepKind::StopMusic);
        }
        ui.add_space(4.0);

        if controls::toolbar_button(ui, "+ Все шаги", theme, true).clicked() {
            add_root = true;
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("ЛЕНТА")
                .size(9.0)
                .color(theme.muted_color())
                .strong(),
        );
        ui.add_space(3.0);

        if rows.is_empty() {
            empty_hint(
                ui,
                "Сценарий пуст",
                "Первый шаг задаст тон всей истории.",
                theme,
            );
        }

        for row in &rows {
            let selected = editor.selection == Selection::Step(row.path.clone());
            ui.horizontal(|ui| {
                ui.add_space(row.depth as f32 * 10.0);
                let branch = row
                    .branch
                    .map(|branch| format!("{branch} · "))
                    .unwrap_or_default();
                let label = RichText::new(format!(
                    "{}{}{}",
                    if row.depth > 0 { "↳ " } else { "" },
                    branch,
                    short(&row.summary, 30)
                ))
                .size(10.5);
                if ui.selectable_label(selected, label).clicked() {
                    select_step = Some(row.path.clone());
                }
            });
        }

        ui.add_space(4.0);
        if let Selection::Step(path) = &editor.selection {
            let path = path.clone();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.small_button("↑").on_hover_text("Выше").clicked() {
                    move_step = Some((path.clone(), -1));
                }
                if ui.small_button("↓").on_hover_text("Ниже").clicked() {
                    move_step = Some((path.clone(), 1));
                }
                if ui.small_button("Удалить").clicked() {
                    delete_step = Some(path.clone());
                }
            });
            if matches!(
                editor.step(&path),
                Some(Step::Condition { .. } | Step::Random { .. })
            ) {
                ui.horizontal(|ui| {
                    if ui.small_button("+ then").clicked() {
                        add_branch = Some(AddTarget::Then(path.clone()));
                    }
                    if ui.small_button("+ else").clicked() {
                        add_branch = Some(AddTarget::Else(path.clone()));
                    }
                });
            }
        }
    });

    if add_root {
        editor.pending_add = Some(AddTarget::Root);
    }
    if let Some(kind) = quick_add {
        editor.insert_step(&AddTarget::Root, kind);
    }
    if let Some(path) = select_step {
        editor.selection = Selection::Step(path);
    }
    if let Some((path, direction)) = move_step {
        editor.move_step(&path, direction);
    }
    if let Some(path) = delete_step {
        editor.delete_step(&path);
    }
    if let Some(target) = add_branch {
        editor.pending_add = Some(target);
    }
}
struct StepRow {
    path: StepPath,
    depth: usize,
    branch: Option<&'static str>,
    summary: String,
}

fn flatten_steps(
    steps: &[Step],
    parent: Option<&StepPath>,
    branch: Branch,
    depth: usize,
    branch_label: Option<&'static str>,
    rows: &mut Vec<StepRow>,
) {
    for (index, step) in steps.iter().enumerate() {
        let path = match parent {
            Some(parent) => parent.child(branch, index),
            None => StepPath::root(index),
        };
        rows.push(StepRow {
            path: path.clone(),
            depth,
            branch: branch_label,
            summary: step_summary(step),
        });
        match step {
            Step::Condition {
                then_branch,
                else_branch,
                ..
            } => {
                flatten_steps(
                    then_branch,
                    Some(&path),
                    Branch::Then,
                    depth + 1,
                    Some("then"),
                    rows,
                );
                flatten_steps(
                    else_branch,
                    Some(&path),
                    Branch::Else,
                    depth + 1,
                    Some("else"),
                    rows,
                );
            }
            Step::Random {
                then_branch,
                else_branch,
                ..
            } => {
                flatten_steps(
                    then_branch,
                    Some(&path),
                    Branch::Then,
                    depth + 1,
                    Some("then"),
                    rows,
                );
                flatten_steps(
                    else_branch,
                    Some(&path),
                    Branch::Else,
                    depth + 1,
                    Some("else"),
                    rows,
                );
            }
            _ => {}
        }
    }
}
pub(super) fn count_steps(steps: &[Step]) -> usize {
    steps
        .iter()
        .map(|step| {
            1 + match step {
                Step::Condition {
                    then_branch,
                    else_branch,
                    ..
                } => count_steps(then_branch) + count_steps(else_branch),
                Step::Random {
                    then_branch,
                    else_branch,
                    ..
                } => count_steps(then_branch) + count_steps(else_branch),
                _ => 0,
            }
        })
        .sum()
}
