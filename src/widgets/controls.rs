use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Response, Rounding, Sense, Stroke,
    Ui,
};

use crate::theme::{blend, with_alpha, AppTheme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Primary,
    Ghost,
    Danger,
}

pub fn toolbar_button(
    ui: &mut Ui,
    label: &str,
    theme: &AppTheme,
    enabled: bool,
) -> Response {
    let font = FontId::new(12.0, egui::FontFamily::Proportional);
    let width = text_width(ui, label, &font) + 24.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), sense(enabled));
    paint(
        ui,
        rect,
        label,
        "",
        theme,
        Kind::Normal,
        enabled,
        &response,
        false,
    );
    response
}

pub fn danger_button(ui: &mut Ui, label: &str, theme: &AppTheme) -> Response {
    let font = FontId::new(12.0, egui::FontFamily::Proportional);
    let width = text_width(ui, label, &font) + 24.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    paint(
        ui,
        rect,
        label,
        "",
        theme,
        Kind::Danger,
        true,
        &response,
        true,
    );
    response
}

pub fn primary_button(
    ui: &mut Ui,
    label: &str,
    theme: &AppTheme,
    enabled: bool,
) -> Response {
    let font = FontId::new(12.0, egui::FontFamily::Proportional);
    let width = text_width(ui, label, &font) + 26.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), sense(enabled));
    paint(
        ui,
        rect,
        label,
        "",
        theme,
        Kind::Primary,
        enabled,
        &response,
        true,
    );
    response
}

pub fn sidebar_button(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    subtitle: &str,
    theme: &AppTheme,
    enabled: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), 44.0),
        sense(enabled),
    );
    paint(
        ui,
        rect,
        label,
        icon,
        theme,
        Kind::Normal,
        enabled,
        &response,
        false,
    );
    if !subtitle.is_empty() {
        ui.painter().text(
            pos2(rect.left() + 42.0, rect.bottom() - 10.0),
            Align2::LEFT_BOTTOM,
            subtitle,
            FontId::new(9.0, egui::FontFamily::Proportional),
            theme.muted_color(),
        );
    }
    response
}

pub fn step_button(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    theme: &AppTheme,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), sense(true));
    paint(
        ui,
        rect,
        label,
        icon,
        theme,
        Kind::Ghost,
        true,
        &response,
        false,
    );
    response
}

pub fn tab_button(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    theme: &AppTheme,
) -> Response {
    let font = FontId::new(12.0, egui::FontFamily::Proportional);
    let width = text_width(ui, label, &font) + 18.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 33.0), Sense::click());
    let text_color = if selected {
        theme.text_color()
    } else if response.hovered() {
        theme.accent_color()
    } else {
        theme.muted_color()
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    if selected {
        let bar = egui::Rect::from_min_size(
            pos2(rect.left() + 6.0, rect.bottom() - 2.0),
            vec2(rect.width() - 12.0, 2.0),
        );
        ui.painter()
            .rect_filled(bar, Rounding::same(1.0), theme.accent_color());
    }
    response
}

pub fn button_at(
    ui: &mut Ui,
    rect: egui::Rect,
    label: &str,
    theme: &AppTheme,
    kind: Kind,
) -> Response {
    let response = ui.interact(
        rect,
        ui.id().with(("modforge_button", label)),
        Sense::click(),
    );
    paint(ui, rect, label, "", theme, kind, true, &response, true);
    response
}

fn paint(
    ui: &Ui,
    rect: egui::Rect,
    label: &str,
    icon: &str,
    theme: &AppTheme,
    kind: Kind,
    enabled: bool,
    response: &Response,
    centered: bool,
) {
    let radius = Rounding::same(theme.button_radius);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();

    let (fill, stroke, text) = if !enabled {
        (
            theme.input_color(),
            Stroke::new(1.0_f32, with_alpha(theme.border_color(), 90)),
            theme.muted_color(),
        )
    } else {
        match kind {
            Kind::Primary => {
                let fill = if pressed {
                    blend(theme.accent_color(), Color32::BLACK, 0.12)
                } else if hovered {
                    blend(theme.accent_color(), Color32::WHITE, 0.12)
                } else {
                    theme.accent_color()
                };
                (
                    fill,
                    Stroke::new(1.0_f32, theme.accent_color()),
                    theme.text_on_accent(),
                )
            }
            Kind::Ghost => {
                let fill = if hovered {
                    blend(theme.input_color(), theme.accent_color(), 0.18)
                } else {
                    theme.input_color()
                };
                (
                    fill,
                    Stroke::new(
                        1.0_f32,
                        if hovered {
                            with_alpha(theme.accent_color(), 150)
                        } else {
                            theme.border_color()
                        },
                    ),
                    theme.text_color(),
                )
            }
            Kind::Danger => (
                if hovered {
                    Color32::from_rgb(0x7f, 0x1d, 0x1d)
                } else {
                    Color32::from_rgb(0x5f, 0x1a, 0x1a)
                },
                Stroke::new(1.0_f32, Color32::from_rgb(0xef, 0x44, 0x44)),
                Color32::WHITE,
            ),
            Kind::Normal => (
                if hovered {
                    blend(AppTheme::rgba(theme.button_bg), theme.accent_color(), 0.2)
                } else {
                    AppTheme::rgba(theme.button_bg)
                },
                Stroke::new(
                    1.0_f32,
                    if hovered {
                        with_alpha(theme.accent_color(), 140)
                    } else {
                        theme.border_color()
                    },
                ),
                theme.text_color(),
            ),
        }
    };

    ui.painter().rect(
        rect,
        radius,
        fill,
        stroke,
    );

    let icon_width = if icon.is_empty() {
        0.0
    } else {
        20.0
    };
    let text_left = rect.left() + 13.0 + icon_width;

    if !icon.is_empty() {
        let icon_rect = egui::Rect::from_min_size(
            pos2(rect.left() + 12.0, rect.top() + (rect.height() - 22.0) / 2.0),
            vec2(20.0, 22.0),
        );
        ui.painter().rect_filled(
            icon_rect,
            Rounding::same(5.0),
            with_alpha(
                if kind == Kind::Primary {
                    theme.text_on_accent()
                } else {
                    theme.accent_color()
                },
                22,
            ),
        );
        ui.painter().text(
            icon_rect.center(),
            Align2::CENTER_CENTER,
            icon,
            FontId::new(11.0, egui::FontFamily::Monospace),
            if kind == Kind::Primary {
                theme.text_on_accent()
            } else {
                theme.accent_color()
            },
        );
    }

    let label_y = if icon.is_empty() {
        rect.center().y
    } else {
        rect.top() + 15.0
    };
    if centered {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::new(11.5, egui::FontFamily::Proportional),
            text,
        );
    } else {
        ui.painter().text(
            pos2(text_left, label_y),
            Align2::LEFT_CENTER,
            label,
            FontId::new(11.5, egui::FontFamily::Proportional),
            text,
        );
    }
}

fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x
}

fn sense(enabled: bool) -> Sense {
    if enabled {
        Sense::click()
    } else {
        Sense::hover()
    }
}
