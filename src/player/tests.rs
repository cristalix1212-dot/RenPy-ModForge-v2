use crate::model::{
    Character, ChoiceOption, CmpOp, Project, Step,
};

use super::{AudioEngine, Phase, Player};

fn project() -> Project {
    Project {
        name: "Player test".to_owned(),
        version: "1.0".to_owned(),
        characters: vec![Character {
            id: "e".to_owned(),
            name: "Eileen".to_owned(),
            color: [255, 255, 255, 255],
            sprites: Vec::new(),
        }],
        steps: vec![
            Step::Say {
                character_id: "e".to_owned(),
                text: "First line".to_owned(),
            },
            Step::Choice {
                prompt: "Choose".to_owned(),
                options: vec![
                    ChoiceOption {
                        text: "Set".to_owned(),
                        set_var: Some(("score".to_owned(), 1)),
                    },
                    ChoiceOption {
                        text: "Skip".to_owned(),
                        set_var: Some(("score".to_owned(), 0)),
                    },
                ],
            },
            Step::Condition {
                var: "score".to_owned(),
                cmp: CmpOp::Eq,
                value: 1,
                then_branch: vec![Step::Say {
                    character_id: "e".to_owned(),
                    text: "Chosen".to_owned(),
                }],
                else_branch: vec![Step::Say {
                    character_id: "e".to_owned(),
                    text: "Skipped".to_owned(),
                }],
            },
        ],
        ..Default::default()
    }
}

#[test]
fn plays_example_novel_to_end() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (project, sources) = crate::io::load_project(
        &root.join("examples/test_novel.modforge"),
    )
    .expect("example project");
    let mut audio = AudioEngine::new();
    let mut player = Player::new(project, sources);
    player.start(&mut audio);

    let mut actions = 0;
    while !player.finished && actions < 500 {
        match player.phase {
            Phase::Typing | Phase::Waiting => player.click(&mut audio),
            Phase::Choice => player.choose(0, &mut audio),
            Phase::Finished => break,
        }
        actions += 1;
    }
    assert!(player.finished, "player did not reach the end");
    assert!(actions > 10);
}

#[test]
fn executes_say_choice_condition_back_and_slots() {
    let mut audio = AudioEngine::new();
    let mut player = Player::new(project(), Vec::new());
    player.start(&mut audio);

    assert_eq!(player.phase, Phase::Typing);
    assert_eq!(player.speaker.as_deref(), Some("Eileen"));
    player.click(&mut audio);
    assert_eq!(player.phase, Phase::Waiting);
    player.click(&mut audio);

    assert_eq!(player.phase, Phase::Choice);
    assert!(player.choices.is_some());
    player.choose(0, &mut audio);
    assert_eq!(player.phase, Phase::Typing);
    player.click(&mut audio);
    assert_eq!(player.typer.visible(), "Chosen");

    player.back(&mut audio);
    assert_eq!(player.phase, Phase::Choice);
    player.back(&mut audio);
    assert_eq!(player.phase, Phase::Waiting);

    player.click(&mut audio);
    assert_eq!(player.phase, Phase::Choice);
    player.choose(0, &mut audio);
    player.click(&mut audio);
    assert!(player.save_slot(1).is_ok());

    player.click(&mut audio);
    assert!(player.finished);
    assert!(player.load_slot(1, &mut audio).is_ok());
    assert!(!player.finished);
    assert_eq!(player.phase, Phase::Typing);
    assert_eq!(player.typer.visible(), "");

    player.click(&mut audio);
    player.click(&mut audio);
    assert_eq!(player.phase, Phase::Finished);

    if let Some(path) = super::slots::slot_path(1) {
        let _ = std::fs::remove_file(path);
    }
}
