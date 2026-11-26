mod code;
mod preview;
mod scene;

use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Ui,
};

use crate::editor::{Editor, EditorMode};
use crate::theme::{blend, display_family, with_alpha, AppTheme};

pub const DESIGN_WIDTH: f32 = 1920.0;
pub const DESIGN_HEIGHT: f32 = 1080.0;

pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    theme: &AppTheme,
    mode: EditorMode,
    show_grid: &mut bool,
) {
    if mode == EditorMode::Code {
        code::show(ui, editor, theme);
        return;
    }

    canvas_header(ui, theme, mode, show_grid);
    ui.add_space(6.0);

    let available = ui.available_size();
    if available.x < 120.0 || available.y < 120.0 {
        return;
    }

    let (outer_rect, _) = ui.allocate_exact_size(available, Sense::hover());
    let padding = 14.0;
    let scale = ((available.x - padding * 2.0) / DESIGN_WIDTH)
        .min((available.y - padding * 2.0) / DESIGN_HEIGHT)
        .max(0.01);
    let canvas_size = vec2(DESIGN_WIDTH * scale, DESIGN_HEIGHT * scale);
    let canvas_rect = Rect::from_center_size(outer_rect.center(), canvas_size);
    let painter = ui.painter_at(outer_rect);

    painter.rect_filled(
        canvas_rect.expand(6.0),
        Rounding::same(4.0),
        blend(theme.panel_color(), theme.canvas_color(), 0.7),
    );
    painter.rect_filled(canvas_rect, Rounding::same(2.0), theme.canvas_color());

    match mode {
        EditorMode::Scene => scene::show(ui, editor, canvas_rect, scale),
        EditorMode::MainMenu => preview::main_menu(ui, editor, canvas_rect, scale),
        EditorMode::DialogueWindow => preview::dialogue(ui, editor, canvas_rect, scale),
        EditorMode::Settings => preview::settings(ui, editor, canvas_rect, scale),
        EditorMode::Code => {}
    }

    if *show_grid && mode == EditorMode::Scene {
        draw_grid(&painter, canvas_rect, scale, theme);
    }

    let border = blend(theme.canvas_color(), theme.text_color(), 0.24);
    painter.rect_stroke(
        canvas_rect,
        Rounding::same(2.0),
        Stroke::new(1.0_f32, border),
    );
    draw_corners(&painter, canvas_rect, theme);
    draw_pill(&painter, canvas_rect, theme);
}

fn canvas_header(
    ui: &mut Ui,
    theme: &AppTheme,
    mode: EditorMode,
    show_grid: &mut bool,
) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(3.0, 13.0), Sense::hover());
        ui.painter().rect_filled(
            rect,
            Rounding::same(1.5),
            with_alpha(theme.accent_color(), 220),
        );
        ui.label(
            RichText::new(format!("ХОЛСТ · {}", mode.label().to_uppercase()))
                .family(display_family())
                .size(12.0)
                .color(theme.text_color()),
        );
        ui.label(
            RichText::new("1920 × 1080")
                .size(10.0)
                .color(theme.muted_color()),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.checkbox(
                show_grid,
                RichText::new("Сетка 40 px")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
            ui.label(
                RichText::new("16:9")
                    .size(10.0)
                    .color(theme.muted_color()),
            );
        });
    });
}

pub(super) fn design_rect(
    canvas: Rect,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    scale: f32,
) -> Rect {
    Rect::from_min_size(
        canvas.min + vec2(x * scale, y * scale),
        vec2(width * scale, height * scale),
    )
}

pub(super) fn draw_selected(painter: &egui::Painter, rect: Rect, theme: &AppTheme) {
    painter.rect_stroke(
        rect.expand(1.0),
        Rounding::same(3.0),
        Stroke::new(1.8_f32, theme.accent_color()),
    );
}

pub(super) fn draw_missing(
    painter: &egui::Painter,
    rect: Rect,
    name: &str,
    theme: &AppTheme,
) {
    painter.rect_filled(rect, Rounding::same(3.0), Color32::from_black_alpha(26));
    dashed_rect(
        painter,
        rect,
        Color32::from_rgb(0xef, 0x44, 0x44),
        6.0,
        4.0,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        name,
        FontId::new(11.0, egui::FontFamily::Proportional),
        theme.text_color(),
    );
}

pub(super) fn dashed_rect(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    dash: f32,
    gap: f32,
) {
    let stroke = Stroke::new(1.3_f32, color);
    dashed_line(painter, rect.left_top(), rect.right_top(), dash, gap, stroke);
    dashed_line(
        painter,
        rect.right_top(),
        rect.right_bottom(),
        dash,
        gap,
        stroke,
    );
    dashed_line(
        painter,
        rect.right_bottom(),
        rect.left_bottom(),
        dash,
        gap,
        stroke,
    );
    dashed_line(
        painter,
        rect.left_bottom(),
        rect.left_top(),
        dash,
        gap,
        stroke,
    );
}

fn dashed_line(
    painter: &egui::Painter,
    start: Pos2,
    end: Pos2,
    dash: f32,
    gap: f32,
    stroke: Stroke,
) {
    let delta = end - start;
    let length = delta.length();
    if length <= 0.1 {
        return;
    }
    let direction = delta / length;
    let mut offset = 0.0;
    while offset < length {
        let segment_end = (offset + dash).min(length);
        painter.line_segment(
            [start + direction * offset, start + direction * segment_end],
            stroke,
        );
        offset += dash + gap;
    }
}

pub(super) fn contrast_text(color: [u8; 4], theme: &AppTheme) -> Color32 {
    if color[3] < 96 {
        return theme.text_color();
    }
    let luminance =
        (0.299 * color[0] as f32 + 0.587 * color[1] as f32 + 0.114 * color[2] as f32) / 255.0;
    if luminance > 0.58 {
        Color32::from_rgb(17, 19, 24)
    } else {
        Color32::WHITE
    }
}

pub(super) fn rgba(color: [u8; 4]) -> Color32 {
    AppTheme::rgba(color)
}

fn draw_grid(painter: &egui::Painter, rect: Rect, scale: f32, theme: &AppTheme) {
    let step = 40.0 * scale;
    if step < 5.0 {
        return;
    }

    let minor = if theme.is_light() {
        Color32::from_black_alpha(12)
    } else {
        Color32::from_white_alpha(9)
    };
    let major = if theme.is_light() {
        Color32::from_black_alpha(22)
    } else {
        Color32::from_white_alpha(16)
    };

    let mut index = 1;
    let mut x = rect.left() + step;
    while x < rect.right() - 0.5 {
        let color = if index % 5 == 0 { major } else { minor };
        painter.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            Stroke::new(1.0_f32, color),
        );
        x += step;
        index += 1;
    }

    let mut index = 1;
    let mut y = rect.top() + step;
    while y < rect.bottom() - 0.5 {
        let color = if index % 5 == 0 { major } else { minor };
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1.0_f32, color),
        );
        y += step;
        index += 1;
    }
}

fn draw_corners(painter: &egui::Painter, rect: Rect, theme: &AppTheme) {
    let len = 16.0;
    let stroke = Stroke::new(1.6_f32, with_alpha(theme.accent_color(), 200));
    for (corner, horizontal, vertical) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.left_bottom(), 1.0, -1.0),
        (rect.right_bottom(), -1.0, -1.0),
    ] {
        painter.line_segment(
            [corner, corner + vec2(horizontal * len, 0.0)],
            stroke,
        );
        painter.line_segment(
            [corner, corner + vec2(0.0, vertical * len)],
            stroke,
        );
    }
}

fn draw_pill(painter: &egui::Painter, canvas: Rect, theme: &AppTheme) {
    let pill = Rect::from_min_size(
        canvas.left_top() + vec2(10.0, 10.0),
        vec2(142.0, 23.0),
    );
    painter.rect(
        pill,
        Rounding::same(4.0),
        with_alpha(theme.panel_color(), 236),
        Stroke::new(1.0_f32, with_alpha(theme.border_color(), 160)),
    );
    painter.text(
        pos2(pill.left() + 8.0, pill.center().y),
        Align2::LEFT_CENTER,
        "1920 × 1080  ·  16:9",
        FontId::new(9.8, egui::FontFamily::Monospace),
        theme.muted_color(),
    );
}
