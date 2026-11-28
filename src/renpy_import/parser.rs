use std::collections::HashMap;

use crate::model::{ChoiceOption, CmpOp, Step, VarOp};

use super::Def;

#[derive(Clone, Debug)]
struct Line {
    indent: usize,
    text: String,
}

pub(super) fn parse_script(
    all_lines: &[String],
    image_defs: &[Def],
    audio_defs: &[Def],
) -> Vec<Step> {
    let labels = collect_labels(all_lines);
    let mut names = image_defs
        .iter()
        .map(|def| def.name.clone())
        .collect::<Vec<_>>();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    let audio_by_path = audio_defs
        .iter()
        .map(|def| (def.path.clone(), def.name.clone()))
        .collect::<HashMap<_, _>>();
    let context = Context {
        image_names: names,
        audio_by_path,
        labels,
    };
    let mut stack = Vec::new();
    let mut menu_counter = 0;
    parse_label("start", &context, &mut stack, &mut menu_counter)
}

struct Context {
    image_names: Vec<String>,
    audio_by_path: HashMap<String, String>,
    labels: HashMap<String, Vec<Line>>,
}

fn collect_labels(all_lines: &[String]) -> HashMap<String, Vec<Line>> {
    let mut labels = HashMap::new();
    let mut index = 0;
    while index < all_lines.len() {
        let raw = &all_lines[index];
        let indent = indent_of(raw);
        let text = raw.trim();
        if indent == 0 && text.starts_with("label ") && text.ends_with(':') {
            let name = text[6..text.len() - 1].trim().to_owned();
            index += 1;
            let mut block = Vec::new();
            while index < all_lines.len() {
                let raw = &all_lines[index];
                let line_indent = indent_of(raw);
                let line_text = raw.trim();
                if line_indent <= indent && line_text.starts_with("label ") {
                    break;
                }
                if !line_text.is_empty() && !line_text.starts_with('#') {
                    block.push(Line {
                        indent: line_indent,
                        text: line_text.to_owned(),
                    });
                }
                index += 1;
            }
            labels.insert(name, block);
        } else {
            index += 1;
        }
    }
    labels
}

fn parse_label(
    name: &str,
    ctx: &Context,
    stack: &mut Vec<String>,
    menu_counter: &mut usize,
) -> Vec<Step> {
    if stack.iter().any(|current| current == name) {
        return vec![Step::Raw {
            code: format!("# цикл jump {name}"),
        }];
    }
    let Some(lines) = ctx.labels.get(name) else {
        return vec![Step::Raw {
            code: format!("# неизвестная метка {name}"),
        }];
    };
    if lines.is_empty() {
        return Vec::new();
    }
    stack.push(name.to_owned());
    let mut index = 0;
    let base = lines[0].indent;
    let steps = parse_block(lines, &mut index, base, ctx, stack, menu_counter);
    stack.pop();
    steps
}

fn parse_block(
    lines: &[Line],
    index: &mut usize,
    base: usize,
    ctx: &Context,
    stack: &mut Vec<String>,
    menu_counter: &mut usize,
) -> Vec<Step> {
    let mut steps = Vec::new();
    while *index < lines.len() {
        let line = &lines[*index];
        if line.indent < base {
            break;
        }
        if line.indent > base {
            let raw = capture_raw(lines, index, base);
            steps.push(Step::Raw { code: raw });
            continue;
        }
        if line.text.starts_with("else:") {
            break;
        }

        if let Some(target) = line.text.strip_prefix("jump ") {
            *index += 1;
            let target = target.trim().trim_matches('"');
            if ctx.labels.contains_key(target) {
                steps.extend(parse_label(target, ctx, stack, menu_counter));
            } else {
                steps.push(Step::Raw {
                    code: format!("jump {target}"),
                });
            }
            continue;
        }

        if line.text == "menu:" {
            steps.extend(parse_menu(lines, index, base, ctx, stack, menu_counter));
            continue;
        }
        if line.text.starts_with("if ") && line.text.ends_with(':') {
            let start = *index;
            if let Some(step) = parse_if(lines, index, base, ctx, stack, menu_counter) {
                steps.push(step);
            } else {
                *index = start;
                let raw = capture_raw(lines, index, base);
                steps.push(Step::Raw { code: raw });
            }
            continue;
        }
        if let Some(rest) = line.text.strip_prefix("scene ") {
            let (asset, rest) = split_image(rest, ctx);
            let (transition, duration) = parse_transition(&rest);
            steps.push(Step::Background {
                asset,
                transition,
                duration,
            });
            *index += 1;
            continue;
        }
        if let Some(rest) = line.text.strip_prefix("show ") {
            let (asset, rest) = split_image(rest, ctx);
            let (x, y, scale, zorder) = parse_transform(&rest);
            let (transition, _) = parse_transition(&rest);
            steps.push(Step::Sprite {
                asset,
                x,
                y,
                scale,
                zorder,
                transition,
            });
            *index += 1;
            continue;
        }
        if let Some(rest) = line.text.strip_prefix("play music ") {
            let path = super::quoted(rest).unwrap_or_default();
            let asset = ctx
                .audio_by_path
                .get(&path)
                .cloned()
                .or_else(|| {
                    path.rsplit('/')
                        .next()
                        .and_then(|file| file.rsplit_once('.').map(|(stem, _)| stem.to_owned()))
                })
                .unwrap_or_else(|| "music".to_owned());
            steps.push(Step::Music {
                asset,
                looped: !rest.contains("noloop"),
            });
            *index += 1;
            continue;
        }
        if line.text == "stop music" {
            steps.push(Step::StopMusic);
            *index += 1;
            continue;
        }
        if line.text == "with hpunch" || line.text == "with vpunch" {
            steps.push(Step::Screamer {
                effect: line.text[5..].to_owned(),
            });
            *index += 1;
            continue;
        }
        if let Some(rest) = line.text.strip_prefix('$') {
            if let Some(step) = parse_variable(rest) {
                steps.push(step);
                *index += 1;
                continue;
            }
        }
        if line.text.contains('"') {
            if let Some(step) = parse_say(&line.text) {
                steps.push(step);
                *index += 1;
                continue;
            }
        }

        let raw = if *index + 1 < lines.len() && lines[*index + 1].indent > base {
            capture_raw(lines, index, base)
        } else {
            *index += 1;
            line.text.clone()
        };
        steps.push(Step::Raw { code: raw });
    }
    steps
}

fn parse_menu(
    lines: &[Line],
    index: &mut usize,
    base: usize,
    ctx: &Context,
    stack: &mut Vec<String>,
    menu_counter: &mut usize,
) -> Vec<Step> {
    let original = lines[*index].text.clone();
    *index += 1;
    let mut prompt = String::new();
    let mut options = Vec::new();
    let mut branches = Vec::new();

    if *index < lines.len() && lines[*index].indent > base {
        let line = &lines[*index];
        if line.text.contains('"') && !line.text.ends_with(':') {
            prompt = super::quoted(&line.text).unwrap_or_default();
            *index += 1;
        }
    }

    let branch_var = format!("__import_menu_{}", *menu_counter);
    *menu_counter += 1;
    let mut option_index = 1i64;

    while *index < lines.len() {
        let line = &lines[*index];
        if line.indent <= base {
            break;
        }
        let option_indent = line.indent;
        if !line.text.ends_with(':') || !line.text.starts_with('"') {
            break;
        }
        let text = super::quoted(&line.text).unwrap_or_default();
        *index += 1;
        let body_base = child_indent(lines, *index, option_indent);
        let body = if *index < lines.len() && lines[*index].indent > option_indent {
            parse_block(lines, index, body_base, ctx, stack, menu_counter)
        } else {
            Vec::new()
        };
        options.push(ChoiceOption {
            text,
            set_var: Some((branch_var.clone(), option_index)),
        });
        branches.push((option_index, body));
        option_index += 1;
    }

    if options.is_empty() {
        return vec![Step::Raw { code: original }];
    }
    let mut steps = vec![Step::Choice { prompt, options }];
    steps.extend(build_condition_chain(&branch_var, &branches, 0));
    steps
}

fn build_condition_chain(var: &str, branches: &[(i64, Vec<Step>)], index: usize) -> Vec<Step> {
    let Some((value, body)) = branches.get(index) else {
        return Vec::new();
    };
    vec![Step::Condition {
        var: var.to_owned(),
        cmp: CmpOp::Eq,
        value: *value,
        then_branch: body.clone(),
        else_branch: build_condition_chain(var, branches, index + 1),
    }]
}

fn parse_if(
    lines: &[Line],
    index: &mut usize,
    base: usize,
    ctx: &Context,
    stack: &mut Vec<String>,
    menu_counter: &mut usize,
) -> Option<Step> {
    let header = lines[*index].text.clone();
    *index += 1;
    let then_base = child_indent(lines, *index, base);
    let then_branch = parse_block(lines, index, then_base, ctx, stack, menu_counter);
    let else_branch = if *index < lines.len()
        && lines[*index].indent == base
        && lines[*index].text.starts_with("else:")
    {
        *index += 1;
        let else_base = child_indent(lines, *index, base);
        parse_block(lines, index, else_base, ctx, stack, menu_counter)
    } else {
        Vec::new()
    };

    let header = header.trim_end_matches(':').trim();
    if let Some(chance) = parse_random_chance(header) {
        return Some(Step::Random {
            chance,
            then_branch,
            else_branch,
        });
    }
    let rest = header.strip_prefix("if ")?.trim();
    let mut parts = rest.split_whitespace();
    let first = parts.next()?;
    let second = parts.next();
    let var = first.to_owned();
    let (cmp, value) = if let Some(op) = second {
        let cmp = match op {
            "==" => CmpOp::Eq,
            "!=" => CmpOp::Ne,
            "<" => CmpOp::Lt,
            "<=" => CmpOp::Le,
            ">" => CmpOp::Gt,
            ">=" => CmpOp::Ge,
            _ => return None,
        };
        let value = parts.next()?.parse::<i64>().ok()?;
        (cmp, value)
    } else if var == "not" {
        return None;
    } else {
        (CmpOp::Eq, 1)
    };
    Some(Step::Condition {
        var,
        cmp,
        value,
        then_branch,
        else_branch,
    })
}

fn parse_variable(rest: &str) -> Option<Step> {
    let rest = rest.trim();
    let (name, op, value) = if let Some((name, value)) = rest.split_once("+=") {
        (name, VarOp::Add, value)
    } else if let Some((name, value)) = rest.split_once("-=") {
        (name, VarOp::Sub, value)
    } else if let Some((name, value)) = rest.split_once('=') {
        (name, VarOp::Set, value)
    } else {
        return None;
    };
    let value = parse_int_value(value.trim())?;
    Some(Step::Variable {
        name: name.trim().to_owned(),
        op,
        value,
    })
}

fn parse_int_value(value: &str) -> Option<i64> {
    match value {
        "True" | "true" => Some(1),
        "False" | "false" => Some(0),
        _ => value.parse::<i64>().ok(),
    }
}

fn parse_say(line: &str) -> Option<Step> {
    let quote = line.find('"')?;
    let text = super::quoted(&line[quote..])?;
    let speaker = line[..quote].trim();
    Some(Step::Say {
        character_id: speaker.to_owned(),
        text,
    })
}

fn parse_random_chance(header: &str) -> Option<u8> {
    if !header.contains("randint") {
        return None;
    }
    header
        .split("randint")
        .nth(1)?
        .split("<= ")
        .nth(1)?
        .trim()
        .parse::<u8>()
        .ok()
}

fn split_image(rest: &str, ctx: &Context) -> (String, String) {
    for name in &ctx.image_names {
        if rest == name {
            return (name.clone(), String::new());
        }
        if let Some(tail) = rest.strip_prefix(name) {
            if tail.starts_with(' ') {
                return (name.clone(), tail.trim().to_owned());
            }
        }
    }
    let mut parts = rest.splitn(2, ' ');
    let name = parts.next().unwrap_or("").to_owned();
    (name, parts.next().unwrap_or("").to_owned())
}

fn parse_transform(rest: &str) -> (f32, f32, f32, i32) {
    let x = number_after(rest, "xpos=").unwrap_or(620.0);
    let y = number_after(rest, "ypos=").unwrap_or(80.0);
    let scale = number_after(rest, "zoom=").unwrap_or(1.0);
    let zorder = rest
        .split("zorder ")
        .nth(1)
        .and_then(|value| value.split_whitespace().next())
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    (x, y, scale, zorder)
}

fn parse_transition(rest: &str) -> (String, f32) {
    let Some(index) = rest.find("with ") else {
        return (String::new(), 0.5);
    };
    let value = rest[index + 5..].trim();
    let duration = value
        .split_once('(')
        .and_then(|(_, tail)| tail.split(')').next())
        .and_then(|number| number.parse::<f32>().ok())
        .unwrap_or(0.5);
    let name = value.split('(').next().unwrap_or(value).trim();
    let transition = if name.contains("Dissolve") {
        "Dissolve".to_owned()
    } else if name.contains("Fade") {
        "Fade".to_owned()
    } else if name.contains("MoveTransition") {
        "linear".to_owned()
    } else if name == "None" {
        String::new()
    } else {
        name.to_owned()
    };
    (transition, duration)
}

fn number_after(rest: &str, key: &str) -> Option<f32> {
    let start = rest.find(key)? + key.len();
    let tail = &rest[start..];
    let end = tail
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-'))
        .unwrap_or(tail.len());
    tail[..end].parse::<f32>().ok()
}

fn child_indent(lines: &[Line], index: usize, parent: usize) -> usize {
    lines
        .get(index)
        .map(|line| {
            if line.indent > parent {
                line.indent
            } else {
                parent + 4
            }
        })
        .unwrap_or(parent + 4)
}

fn capture_raw(lines: &[Line], index: &mut usize, base: usize) -> String {
    let mut code = String::new();
    while *index < lines.len() && lines[*index].indent >= base {
        if !code.is_empty() {
            code.push('\n');
        }
        code.push_str(lines[*index].text.as_str());
        *index += 1;
    }
    code
}

fn indent_of(line: &str) -> usize {
    line.chars().take_while(|ch| *ch == ' ').count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defs() -> (Vec<Def>, Vec<Def>) {
        (
            vec![
                Def {
                    name: "bg room".to_owned(),
                    path: "images/bg room.png".to_owned(),
                },
                Def {
                    name: "eileen smile".to_owned(),
                    path: "images/eileen smile.png".to_owned(),
                },
            ],
            vec![Def {
                name: "theme".to_owned(),
                path: "audio/theme.ogg".to_owned(),
            }],
        )
    }

    #[test]
    fn parses_generated_subset() {
        let (images, audio) = defs();
        let lines = vec![
            "label start:".to_owned(),
            "    scene bg room with Dissolve(0.5)".to_owned(),
            "    show eileen smile at Transform(xpos=100, ypos=200, zoom=1.2) zorder 5 with MoveTransition(0.35)".to_owned(),
            "    e \"Hello\"".to_owned(),
            "    play music \"audio/theme.ogg\" noloop".to_owned(),
            "    $ score = 2".to_owned(),
            "    if score >= 2:".to_owned(),
            "        \"High\"".to_owned(),
            "    else:".to_owned(),
            "        \"Low\"".to_owned(),
            "    menu:".to_owned(),
            "        \"Go\":".to_owned(),
            "            $ score += 1".to_owned(),
            "    stop music".to_owned(),
        ];
        let steps = parse_script(&lines, &images, &audio);
        assert!(matches!(steps[0], Step::Background { .. }));
        assert!(matches!(steps[1], Step::Sprite { .. }));
        assert!(matches!(steps[2], Step::Say { .. }));
        assert!(matches!(steps[3], Step::Music { looped: false, .. }));
        assert!(matches!(steps[4], Step::Variable { .. }));
        assert!(matches!(steps[5], Step::Condition { .. }));
        assert!(matches!(steps[6], Step::Choice { .. }));
        assert!(steps.iter().any(|step| matches!(step, Step::StopMusic)));
    }
}
