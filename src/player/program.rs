use crate::model::{CmpOp, Project, Step};

#[derive(Clone, Debug)]
pub enum Instruction {
    Step(Step),
    Jump(usize),
    Condition {
        var: String,
        cmp: CmpOp,
        value: i64,
        then_pc: usize,
        else_pc: usize,
        end_pc: usize,
    },
    Random {
        chance: u8,
        then_pc: usize,
        else_pc: usize,
        end_pc: usize,
    },
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

impl Program {
    pub fn compile(project: &Project) -> Self {
        let mut instructions = Vec::new();
        compile_steps(&project.steps, &mut instructions);
        Self { instructions }
    }
}

fn compile_steps(steps: &[Step], out: &mut Vec<Instruction>) {
    for step in steps {
        match step {
            Step::Condition {
                var,
                cmp,
                value,
                then_branch,
                else_branch,
            } => {
                let condition_pc = out.len();
                out.push(Instruction::Condition {
                    var: var.clone(),
                    cmp: cmp.clone(),
                    value: *value,
                    then_pc: 0,
                    else_pc: 0,
                    end_pc: 0,
                });
                let then_pc = out.len();
                compile_steps(then_branch, out);
                let jump_pc = out.len();
                out.push(Instruction::Jump(0));
                let else_pc = out.len();
                compile_steps(else_branch, out);
                let end_pc = out.len();

                out[condition_pc] = Instruction::Condition {
                    var: var.clone(),
                    cmp: cmp.clone(),
                    value: *value,
                    then_pc,
                    else_pc,
                    end_pc,
                };
                out[jump_pc] = Instruction::Jump(end_pc);
            }
            Step::Random {
                chance,
                then_branch,
                else_branch,
            } => {
                let random_pc = out.len();
                out.push(Instruction::Random {
                    chance: *chance,
                    then_pc: 0,
                    else_pc: 0,
                    end_pc: 0,
                });
                let then_pc = out.len();
                compile_steps(then_branch, out);
                let jump_pc = out.len();
                out.push(Instruction::Jump(0));
                let else_pc = out.len();
                compile_steps(else_branch, out);
                let end_pc = out.len();

                out[random_pc] = Instruction::Random {
                    chance: *chance,
                    then_pc,
                    else_pc,
                    end_pc,
                };
                out[jump_pc] = Instruction::Jump(end_pc);
            }
            other => out.push(Instruction::Step(other.clone())),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{CmpOp, Step};

    use super::{Instruction, Program};

    #[test]
    fn compiles_condition_with_then_and_else() {
        let project = crate::model::Project {
            steps: vec![Step::Condition {
                var: "score".to_owned(),
                cmp: CmpOp::Eq,
                value: 1,
                then_branch: vec![Step::Raw {
                    code: "then".to_owned(),
                }],
                else_branch: vec![Step::Raw {
                    code: "else".to_owned(),
                }],
            }],
            ..Default::default()
        };
        let program = Program::compile(&project);
        match &program.instructions[0] {
            Instruction::Condition {
                then_pc,
                else_pc,
                end_pc,
                ..
            } => {
                assert!(*then_pc < *else_pc);
                assert!(*else_pc <= *end_pc);
            }
            _ => panic!("condition expected"),
        }
        assert!(matches!(
            program.instructions[2],
            Instruction::Jump(target) if target == 4
        ));
        assert_eq!(program.instructions.len(), 4);
    }
}
