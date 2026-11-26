use crate::model::{Asset, AssetKind, Project, Step};

use super::{AddTarget, Editor, Selection, StepKind, StepPath};

fn editor() -> Editor {
    Editor::new(Project {
        name: "Test".to_owned(),
        version: "1.0".to_owned(),
        ..Default::default()
    })
}

#[test]
fn inserts_root_and_nested_steps_and_navigates_them() {
    let mut editor = editor();
    editor.insert_step(&AddTarget::Root, StepKind::Condition);
    let root = StepPath::root(0);
    assert_eq!(editor.selection, Selection::Step(root.clone()));
    assert!(matches!(editor.step(&root), Some(Step::Condition { .. })));

    editor.insert_step(&AddTarget::Then(root.clone()), StepKind::Say);
    let nested = root.child(super::Branch::Then, 0);
    assert_eq!(editor.selection, Selection::Step(nested.clone()));
    assert!(matches!(editor.step(&nested), Some(Step::Say { .. })));

    editor.set_step(
        &nested,
        Step::Raw {
            code: "    $ persistent.seen = True".to_owned(),
        },
    );
    assert!(matches!(editor.step(&nested), Some(Step::Raw { .. })));
}

#[test]
fn moves_and_deletes_steps_in_the_same_branch() {
    let mut editor = editor();
    editor.insert_step(&AddTarget::Root, StepKind::Background);
    editor.insert_step(&AddTarget::Root, StepKind::Say);
    editor.insert_step(&AddTarget::Root, StepKind::Raw);
    assert_eq!(editor.project.steps.len(), 3);

    editor.move_step(&StepPath::root(2), -1);
    assert!(matches!(editor.project.steps[1], Step::Raw { .. }));
    assert!(matches!(editor.project.steps[2], Step::Say { .. }));

    editor.delete_step(&StepPath::root(1));
    assert_eq!(editor.project.steps.len(), 2);
    assert_eq!(editor.selection, Selection::None);
}

#[test]
fn asset_removal_keeps_selection_indices_consistent() {
    let mut project = Project::default();
    for name in ["a", "b", "c"] {
        project.assets.push(Asset {
            name: name.to_owned(),
            kind: AssetKind::Background,
            path: format!("images/{name}.png"),
        });
    }
    let mut editor = Editor::new(project);
    editor.selection = Selection::Asset(2);
    editor.remove_asset(0);
    assert_eq!(editor.selection, Selection::Asset(1));
    assert_eq!(editor.project.assets.len(), 2);
    assert_eq!(editor.asset_sources.len(), 2);
}

#[test]
fn path_roundtrip_for_three_levels() {
    let mut editor = editor();
    editor.insert_step(&AddTarget::Root, StepKind::Condition);
    let root = StepPath::root(0);
    editor.insert_step(&AddTarget::Then(root.clone()), StepKind::Random);
    let random = root.child(super::Branch::Then, 0);
    editor.insert_step(&AddTarget::Else(random.clone()), StepKind::Screamer);
    let leaf = random.child(super::Branch::Else, 0);

    assert!(matches!(editor.step(&leaf), Some(Step::Screamer { .. })));
    assert!(editor.step_mut(&leaf).is_some());
}
