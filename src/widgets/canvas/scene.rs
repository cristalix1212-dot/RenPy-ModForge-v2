use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Rect, Rounding, Sense, Ui,
};

use crate::editor::{AddTarget, Editor, Selection, StepPath};
use crate::model::{AssetKind, Step};
use crate::theme::{display_family, AppTheme};
use crate::widgets::controls;

use super::{
    design_rect, draw_missing, draw_selected, rgba, DESIGN_HEIGHT, DESIGN_WIDTH,
};

struct BackgroundVisual {
    name: String,
    asset_index: Option<usize>,
}

struct SpriteVisual {
    name: String,
    asset_index: Option<usize>,
    step_path: StepPath,
    x: f32,
    y: f32,
    scale: f32,
    zorder: i32,
    texture: Option<egui::TextureHandle>,
}

pub(super) fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    canvas: Rect,
    canvas_scale: f32,
) {
    let preview = editor.project.theme.clone();
    let cutoff = match &editor.selection {
        Selection::Step(path) if path.0.len() == 1 => path.0[0].index,
        _ => usize::MAX,
    };

    let mut background = None;
    let mut sprites = Vec::new();

    for (index, step) in editor.project.steps.iter().enumerate() {
        if index > cutoff {
            break;
        }
        match step {
            Step::Background { asset, .. } => {
                sprites.clear();
                background = Some(BackgroundVisual {
                    name: asset.clone(),
                    asset_index: find_asset(editor, asset, AssetKind::Background),
                });
            }
            Step::Sprite {
                asset,
                x,
                y,
                scale,
                zorder,
                ..
            } => {
                sprites.push(SpriteVisual {
                    name: asset.clone(),
                    asset_index: find_asset(editor, asset, AssetKind::Sprite),
                    step_path: StepPath::root(index),
                    x: *x,
                    y: *y,
                    scale: *scale,
                    zorder: *zorder,
                    texture: None,
                });
            }
            _ => {}
        }
    }

    // A nested step is not part of the linear root preview, but selecting it
    // should still make it draggable on the canvas.
    if let Selection::Step(path) = editor.selection.clone() {
        if path.0.len() > 1 {
            if let Some(selected_step) = editor.step_cloned(&path) {
                match selected_step {
                    Step::Background { asset, .. } => {
                        background = Some(BackgroundVisual {
                            name: asset.clone(),
                            asset_index: find_asset(editor, &asset, AssetKind::Background),
                        });
                    }
                    Step::Sprite {
                        asset,
                        x,
                        y,
                        scale,
                        zorder,
                        ..
                    } => {
                        sprites.push(SpriteVisual {
                            name: asset.clone(),
                            asset_index: find_asset(editor, &asset, AssetKind::Sprite),
                            step_path: path,
                            x,
                            y,
                            scale,
                            zorder,
                            texture: None,
                        });
                    }
                    _ => {}
                }
            }
        }
    }

    let background_texture = background
        .as_ref()
        .and_then(|item| item.asset_index)
        .and_then(|index| editor.asset_texture(ui.ctx(), index));

    for sprite in &mut sprites {
        sprite.texture = sprite
            .asset_index
            .and_then(|index| editor.asset_texture(ui.ctx(), index));
    }

    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, Rounding::same(2.0), preview.canvas_color());

    if let Some(item) = &background {
        if let Some(texture) = &background_texture {
            painter.image(
                texture.id(),
                canvas,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            draw_missing(&painter, canvas, &item.name, &preview);
        }
    }

    if editor.project.steps.is_empty() {
        draw_cover(ui, editor, &painter, canvas, &preview);
        return;
    }

    if background.is_none() && sprites.is_empty() {
        painter.text(
            canvas.center(),
            Align2::CENTER_CENTER,
            "Добавьте фон на холст",
            FontId::new(13.0, egui::FontFamily::Proportional),
            preview.muted_color(),
        );
        return;
    }

    sprites.sort_by_key(|sprite| sprite.zorder);

    for (order, sprite) in sprites.iter().enumerate() {
        let (width, height) = sprite
            .texture
            .as_ref()
            .map(|texture| {
                let size = texture.size_vec2();
                (size.x * sprite.scale.max(0.01), size.y * sprite.scale.max(0.01))
            })
            .unwrap_or((260.0, 360.0));
        let full_rect = design_rect(canvas, sprite.x, sprite.y, width, height, canvas_scale);
        let hit_rect = full_rect.intersect(canvas);
        if hit_rect.width() < 1.0 || hit_rect.height() < 1.0 {
            continue;
        }

        if let Some(texture) = &sprite.texture {
            painter.image(
                texture.id(),
                full_rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            draw_missing(&painter, hit_rect, &sprite.name, &preview);
        }

        if editor.selection == Selection::Step(sprite.step_path.clone()) {
            draw_selected(&painter, hit_rect, &preview);
        }

        let response = ui.interact(
            hit_rect,
            ui.id().with(("scene_sprite", order)),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            editor.selection = Selection::Step(sprite.step_path.clone());
        }
        if response.dragged() {
            let delta = response.drag_delta() / canvas_scale.max(0.001);
            if let Some(Step::Sprite { x, y, .. }) = editor.step_mut(&sprite.step_path) {
                *x = (*x + delta.x).clamp(0.0, DESIGN_WIDTH - 20.0);
                *y = (*y + delta.y).clamp(0.0, DESIGN_HEIGHT - 20.0);
            }
            editor.selection = Selection::Step(sprite.step_path.clone());
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
}

fn find_asset(editor: &Editor, name: &str, kind: AssetKind) -> Option<usize> {
    editor
        .project
        .assets
        .iter()
        .position(|asset| asset.kind == kind && asset.name == name)
}

fn draw_cover(
    ui: &mut Ui,
    editor: &mut Editor,
    painter: &egui::Painter,
    canvas: Rect,
    theme: &AppTheme,
) {
    painter.circle_filled(
        canvas.center() - vec2(0.0, canvas.height() * 0.17),
        canvas.height() * 0.27,
        rgba(with_alpha(theme.accent, 10)),
    );

    if let Some(texture) = editor.cover_texture(ui.ctx()) {
        let size = texture.size_vec2();
        let max_width = canvas.width() * 0.29;
        let max_height = canvas.height() * 0.43;
        let scale = (max_width / size.x).min(max_height / size.y);
        let image_size = size * scale;
        let image_rect = Rect::from_center_size(
            canvas.center() - vec2(0.0, canvas.height() * 0.17),
            image_size,
        );
        let tint = if theme.is_light() {
            Color32::from_rgb(76, 68, 96)
        } else {
            Color32::from_rgb(235, 230, 216)
        };
        painter.image(
            texture.id(),
            image_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            tint,
        );
    }

    let title_y = canvas.center().y + canvas.height() * 0.12;
    painter.text(
        pos2(canvas.center().x, title_y),
        Align2::CENTER_CENTER,
        "RenPy ModForge",
        FontId::new(24.0, display_family()),
        theme.text_color(),
    );
    painter.text(
        pos2(canvas.center().x, title_y + 27.0),
        Align2::CENTER_CENTER,
        format!(
            "{} · начните с фона и первого шага",
            editor.project_name()
        ),
        FontId::new(10.5, egui::FontFamily::Proportional),
        theme.muted_color(),
    );

    let button_width = 178.0;
    let button_height = 34.0;
    let gap = 10.0;
    let total = button_width * 2.0 + gap;
    let left = canvas.center().x - total / 2.0;
    let y = canvas.bottom() - 68.0;
    let import_rect = Rect::from_min_size(pos2(left, y), vec2(button_width, button_height));
    let step_rect = Rect::from_min_size(
        pos2(left + button_width + gap, y),
        vec2(button_width, button_height),
    );

    if controls::button_at(
        ui,
        import_rect,
        "Загрузить фон",
        theme,
        controls::Kind::Primary,
    )
    .clicked()
    {
        editor.start_import(ui.ctx(), AssetKind::Background);
    }
    if controls::button_at(
        ui,
        step_rect,
        "+ Первый шаг",
        theme,
        controls::Kind::Normal,
    )
    .clicked()
    {
        editor.pending_add = Some(AddTarget::Root);
    }
}

fn with_alpha(color: [u8; 4], alpha: u8) -> [u8; 4] {
    [color[0], color[1], color[2], alpha]
}
