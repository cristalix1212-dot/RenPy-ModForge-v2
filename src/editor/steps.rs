use crate::model::{AssetKind, ChoiceOption, CmpOp, Step, VarOp};

use super::{AddTarget, Branch, Editor, Selection, StepKind, StepPath, StepSegment};

impl Editor {
    pub fn step(&self, path: &StepPath) -> Option<&Step> {
        step_at(&self.project.steps, &path.0)
    }

    pub fn step_mut(&mut self, path: &StepPath) -> Option<&mut Step> {
        step_at_mut(&mut self.project.steps, &path.0)
    }

    pub fn set_step(&mut self, path: &StepPath, step: Step) {
        if let Some(target) = self.step_mut(path) {
            *target = step;
        }
    }

    pub fn step_cloned(&self, path: &StepPath) -> Option<Step> {
        self.step(path).cloned()
    }

    pub fn delete_step(&mut self, path: &StepPath) {
        if let Some((steps, index)) = self.siblings_mut(path) {
            if index < steps.len() {
                steps.remove(index);
            }
        }
        self.selection = Selection::None;
    }

    pub fn move_step(&mut self, path: &StepPath, direction: i32) {
        let Some((steps, index)) = self.siblings_mut(path) else {
            return;
        };
        let new_index = if direction < 0 {
            index.checked_sub(1)
        } else {
            (index + 1 < steps.len()).then_some(index + 1)
        };
        let Some(new_index) = new_index else {
            return;
        };
        steps.swap(index, new_index);
        if self.selection == Selection::Step(path.clone()) {
            self.selection = Selection::Step(path.with_last_index(new_index));
        }
    }

    pub fn insert_step(&mut self, target: &AddTarget, kind: StepKind) {
        let step = self.make_step(kind);
        let path = match target {
            AddTarget::Root => {
                let index = self.project.steps.len();
                self.project.steps.push(step);
                StepPath::root(index)
            }
            AddTarget::Then(parent) => {
                if let Some(steps) = self.branch_mut(parent, Branch::Then) {
                    let index = steps.len();
                    steps.push(step);
                    parent.child(Branch::Then, index)
                } else {
                    return;
                }
            }
            AddTarget::Else(parent) => {
                if let Some(steps) = self.branch_mut(parent, Branch::Else) {
                    let index = steps.len();
                    steps.push(step);
                    parent.child(Branch::Else, index)
                } else {
                    return;
                }
            }
        };
        self.selection = Selection::Step(path);
        self.pending_add = None;
    }

    pub fn branch_mut(&mut self, path: &StepPath, branch: Branch) -> Option<&mut Vec<Step>> {
        let step = self.step_mut(path)?;
        match (step, branch) {
            (Step::Condition { then_branch, .. }, Branch::Then) => Some(then_branch),
            (Step::Condition { else_branch, .. }, Branch::Else) => Some(else_branch),
            (Step::Random { then_branch, .. }, Branch::Then) => Some(then_branch),
            (Step::Random { else_branch, .. }, Branch::Else) => Some(else_branch),
            _ => None,
        }
    }

    pub fn siblings_mut(&mut self, path: &StepPath) -> Option<(&mut Vec<Step>, usize)> {
        let segments = &path.0;
        let last = segments.last()?;
        if segments.len() == 1 {
            return Some((&mut self.project.steps, last.index));
        }
        let parent_path = StepPath(segments[..segments.len() - 1].to_vec());
        let parent = self.step_mut(&parent_path)?;
        let steps = match (parent, last.branch) {
            (Step::Condition { then_branch, .. }, Branch::Then) => then_branch,
            (Step::Condition { else_branch, .. }, Branch::Else) => else_branch,
            (Step::Random { then_branch, .. }, Branch::Then) => then_branch,
            (Step::Random { else_branch, .. }, Branch::Else) => else_branch,
            _ => return None,
        };
        Some((steps, last.index))
    }

    fn make_step(&self, kind: StepKind) -> Step {
        let first_background = self
            .project
            .assets
            .iter()
            .find(|asset| asset.kind == AssetKind::Background)
            .map(|asset| asset.name.clone())
            .unwrap_or_default();
        let first_sprite = self
            .project
            .assets
            .iter()
            .find(|asset| asset.kind == AssetKind::Sprite)
            .map(|asset| asset.name.clone())
            .unwrap_or_default();
        let first_audio = self
            .project
            .assets
            .iter()
            .find(|asset| asset.kind == AssetKind::Audio)
            .map(|asset| asset.name.clone())
            .unwrap_or_default();
        let first_character = self
            .project
            .characters
            .first()
            .map(|character| character.id.clone())
            .unwrap_or_default();

        match kind {
            StepKind::Background => Step::Background {
                asset: first_background,
                transition: "Dissolve".to_owned(),
                duration: 0.5,
            },
            StepKind::Sprite => Step::Sprite {
                asset: first_sprite,
                x: 760.0,
                y: 300.0,
                scale: 1.0,
                zorder: 10,
                transition: "Dissolve".to_owned(),
            },
            StepKind::Say => Step::Say {
                character_id: first_character,
                text: "Новая реплика".to_owned(),
            },
            StepKind::Choice => Step::Choice {
                prompt: "Что выберете?".to_owned(),
                options: vec![
                    ChoiceOption {
                        text: "Вариант 1".to_owned(),
                        set_var: None,
                    },
                    ChoiceOption {
                        text: "Вариант 2".to_owned(),
                        set_var: None,
                    },
                ],
            },
            StepKind::Variable => Step::Variable {
                name: "score".to_owned(),
                op: VarOp::Set,
                value: 0,
            },
            StepKind::Condition => Step::Condition {
                var: "score".to_owned(),
                cmp: CmpOp::Eq,
                value: 0,
                then_branch: Vec::new(),
                else_branch: Vec::new(),
            },
            StepKind::Random => Step::Random {
                chance: 50,
                then_branch: Vec::new(),
                else_branch: Vec::new(),
            },
            StepKind::Screamer => Step::Screamer {
                effect: "hpunch".to_owned(),
            },
            StepKind::Music => Step::Music {
                asset: first_audio,
                looped: true,
            },
            StepKind::StopMusic => Step::StopMusic,
            StepKind::Raw => Step::Raw {
                code: "# Ваш код Ren'Py".to_owned(),
            },
        }
    }
}

pub fn step_summary(step: &Step) -> String {
    match step {
        Step::Background { asset, .. } => format!("Фон · {asset}"),
        Step::Sprite { asset, .. } => format!("Спрайт · {asset}"),
        Step::Say {
            character_id,
            text,
        } => {
            let speaker = if character_id.is_empty() {
                "Рассказчик"
            } else {
                character_id
            };
            format!("Реплика · {speaker}: {}", truncate(text, 34))
        }
        Step::Choice { options, .. } => format!("Выбор · {} варианта", options.len()),
        Step::Variable { name, op, value } => {
            let op = match op {
                VarOp::Set => "=",
                VarOp::Add => "+=",
                VarOp::Sub => "-=",
            };
            format!("Переменная · {name} {op} {value}")
        }
        Step::Condition { var, cmp, value, .. } => {
            let cmp = match cmp {
                CmpOp::Eq => "==",
                CmpOp::Ne => "!=",
                CmpOp::Lt => "<",
                CmpOp::Le => "<=",
                CmpOp::Gt => ">",
                CmpOp::Ge => ">=",
            };
            format!("Если · {var} {cmp} {value}")
        }
        Step::Random { chance, .. } => format!("Шанс · {chance}%"),
        Step::Screamer { effect } => format!("Скример · {effect}"),
        Step::Music { asset, looped } => {
            format!("Музыка · {asset}{}", if *looped { " (loop)" } else { "" })
        }
        Step::StopMusic => "Стоп музыка".to_owned(),
        Step::Raw { .. } => "Код Ren'Py".to_owned(),
    }
}

fn truncate(text: &str, limit: usize) -> String {
    let mut result = text.chars().take(limit).collect::<String>();
    if text.chars().count() > limit {
        result.push('…');
    }
    result
}

fn step_at<'a>(steps: &'a [Step], path: &[StepSegment]) -> Option<&'a Step> {
    let first = path.first()?;
    let step = steps.get(first.index)?;
    if path.len() == 1 {
        return Some(step);
    }
    let branch = path[1].branch;
    let children = match step {
        Step::Condition {
            then_branch,
            else_branch,
            ..
        } => match branch {
            Branch::Then => then_branch,
            Branch::Else => else_branch,
            Branch::Root => return None,
        },
        Step::Random {
            then_branch,
            else_branch,
            ..
        } => match branch {
            Branch::Then => then_branch,
            Branch::Else => else_branch,
            Branch::Root => return None,
        },
        _ => return None,
    };
    step_at(children, &path[1..])
}

fn step_at_mut<'a>(steps: &'a mut [Step], path: &[StepSegment]) -> Option<&'a mut Step> {
    let first = path.first()?;
    if path.len() == 1 {
        return steps.get_mut(first.index);
    }
    let branch = path[1].branch;
    let step = steps.get_mut(first.index)?;
    let children = match step {
        Step::Condition {
            then_branch,
            else_branch,
            ..
        } => match branch {
            Branch::Then => then_branch,
            Branch::Else => else_branch,
            Branch::Root => return None,
        },
        Step::Random {
            then_branch,
            else_branch,
            ..
        } => match branch {
            Branch::Then => then_branch,
            Branch::Else => else_branch,
            Branch::Root => return None,
        },
        _ => return None,
    };
    step_at_mut(children, &path[1..])
}
