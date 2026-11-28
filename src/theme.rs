use std::fs;
use std::io;
use std::path::PathBuf;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Response, RichText, Rounding, Sense,
    Stroke, TextStyle, Ui,
};
use serde::{Deserialize, Serialize};

pub const DISPLAY_FAMILY: &str = "Display";

pub fn display_family() -> FontFamily {
    FontFamily::Name(DISPLAY_FAMILY.into())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AppTheme {
    pub canvas_bg: [u8; 4],
    pub panel_bg: [u8; 4],
    pub button_bg: [u8; 4],
    pub input_bg: [u8; 4],
    pub text: [u8; 4],
    pub text_muted: [u8; 4],
    pub accent: [u8; 4],
    pub button_radius: f32,
}

const fn rgba(hex: u32) -> [u8; 4] {
    [
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
        255,
    ]
}

impl AppTheme {
    pub const OBSIDIAN_DARK: Self = Self {
        canvas_bg: rgba(0x0b0d12),
        panel_bg: rgba(0x11151d),
        button_bg: rgba(0x1a202c),
        input_bg: rgba(0x0f131a),
        text: rgba(0xebf0f8),
        text_muted: rgba(0x7d8694),
        accent: rgba(0x7c3aed),
        button_radius: 6.0,
    };

    pub const MIDNIGHT_BLUE: Self = Self {
        canvas_bg: rgba(0x0a1020),
        panel_bg: rgba(0x0f1830),
        button_bg: rgba(0x16213f),
        input_bg: rgba(0x0c1428),
        text: rgba(0xe4ecff),
        text_muted: rgba(0x7e8fb0),
        accent: rgba(0x3b82f6),
        button_radius: 6.0,
    };

    pub const CYBER_NEON: Self = Self {
        canvas_bg: rgba(0x0a0f0a),
        panel_bg: rgba(0x0f1a12),
        button_bg: rgba(0x142a1c),
        input_bg: rgba(0x0b1a10),
        text: rgba(0xd8ffe6),
        text_muted: rgba(0x6fa984),
        accent: rgba(0x14f0b4),
        button_radius: 4.0,
    };

    pub const SOFT_LIGHT: Self = Self {
        canvas_bg: rgba(0xf4f4f6),
        panel_bg: rgba(0xffffff),
        button_bg: rgba(0xe6e6ea),
        input_bg: rgba(0xfafafc),
        text: rgba(0x1a1a1f),
        text_muted: rgba(0x6b6b76),
        accent: rgba(0x6d28d9),
        button_radius: 8.0,
    };

    pub fn presets() -> [(&'static str, AppTheme); 4] {
        [
            ("Obsidian Dark", Self::OBSIDIAN_DARK),
            ("Midnight Blue", Self::MIDNIGHT_BLUE),
            ("Cyber Neon", Self::CYBER_NEON),
            ("Soft Light", Self::SOFT_LIGHT),
        ]
    }

    pub fn preset_name(&self) -> Option<&'static str> {
        Self::presets()
            .into_iter()
            .find_map(|(name, preset)| (preset == *self).then_some(name))
    }

    pub fn rgba(color: [u8; 4]) -> Color32 {
        Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3])
    }

    pub fn canvas_color(&self) -> Color32 {
        Self::rgba(self.canvas_bg)
    }

    pub fn panel_color(&self) -> Color32 {
        Self::rgba(self.panel_bg)
    }

    pub fn input_color(&self) -> Color32 {
        Self::rgba(self.input_bg)
    }

    pub fn text_color(&self) -> Color32 {
        Self::rgba(self.text)
    }

    pub fn muted_color(&self) -> Color32 {
        Self::rgba(self.text_muted)
    }

    pub fn accent_color(&self) -> Color32 {
        Self::rgba(self.accent)
    }

    pub fn is_light(&self) -> bool {
        luminance(self.canvas_color()) > 0.5
    }

    pub fn border_color(&self) -> Color32 {
        blend(self.panel_color(), self.text_color(), 0.16)
    }

    pub fn text_on_accent(&self) -> Color32 {
        if luminance(self.accent_color()) > 0.58 {
            Color32::from_rgb(12, 16, 20)
        } else {
            Color32::WHITE
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let text = self.text_color();
        let muted = self.muted_color();
        let panel = self.panel_color();
        let button = Self::rgba(self.button_bg);
        let input = self.input_color();
        let accent = self.accent_color();
        let border = self.border_color();
        let radius = Rounding::same(self.button_radius);

        let mut visuals = if self.is_light() {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };

        visuals.override_text_color = Some(text);
        visuals.panel_fill = panel;
        visuals.window_fill = panel;
        visuals.extreme_bg_color = input;
        visuals.faint_bg_color = blend(panel, text, 0.035);
        visuals.code_bg_color = input;
        visuals.hyperlink_color = accent;
        visuals.window_rounding = Rounding::same(self.button_radius + 2.0);
        visuals.menu_rounding = radius;
        visuals.window_stroke = Stroke::new(1.0_f32, border);
        visuals.selection.bg_fill = with_alpha(accent, 180);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.text_on_accent());
        visuals.button_frame = true;
        visuals.collapsing_header_frame = false;
        visuals.striped = false;
        visuals.slider_trailing_fill = true;

        visuals.widgets.noninteractive.bg_fill = panel;
        visuals.widgets.noninteractive.weak_bg_fill = panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, muted);
        visuals.widgets.noninteractive.rounding = radius;

        visuals.widgets.inactive.bg_fill = button;
        visuals.widgets.inactive.weak_bg_fill = button;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text);
        visuals.widgets.inactive.rounding = radius;

        visuals.widgets.hovered.bg_fill = blend(button, accent, 0.22);
        visuals.widgets.hovered.weak_bg_fill = blend(button, accent, 0.22);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text);
        visuals.widgets.hovered.rounding = radius;

        visuals.widgets.active.bg_fill = accent;
        visuals.widgets.active.weak_bg_fill = accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_on_accent());
        visuals.widgets.active.rounding = radius;

        visuals.widgets.open = visuals.widgets.active;

        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style.visuals.override_text_color = Some(text);
            style.spacing.item_spacing = vec2(8.0, 7.0);
            style.spacing.button_padding = vec2(12.0, 7.0);
            style.spacing.interact_size.y = 28.0;
            style
                .text_styles
                .insert(TextStyle::Heading, FontId::new(21.0, display_family()));
            style
                .text_styles
                .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
            style.text_styles.insert(
                TextStyle::Button,
                FontId::new(13.5, FontFamily::Proportional),
            );
            style.text_styles.insert(
                TextStyle::Small,
                FontId::new(11.5, FontFamily::Proportional),
            );
        });
    }

    pub fn load_from_disk() -> Self {
        let Some(path) = theme_path() else {
            return Self::default();
        };
        if !path.exists() {
            return Self::default();
        }
        match fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(theme) => {
                    log::info!("theme loaded from {}", path.display());
                    theme
                }
                Err(err) => {
                    log::warn!("theme.json is corrupted ({err}), using defaults");
                    Self::default()
                }
            },
            Err(err) => {
                log::warn!("cannot read theme.json ({err}), using defaults");
                Self::default()
            }
        }
    }

    pub fn save_to_disk(&self) -> io::Result<()> {
        let path = theme_path()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "exe directory not found"))?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        fs::write(&path, json)?;
        log::info!("theme saved to {}", path.display());
        Ok(())
    }
}

impl Default for AppTheme {
    fn default() -> Self {
        Self::OBSIDIAN_DARK
    }
}

pub fn theme_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join("theme.json"))
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let value = value as f32 / 255.0;
        if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ThemeWindowResult {
    pub changed: bool,
    pub export: bool,
    pub import: bool,
}

pub fn theme_window(
    ctx: &egui::Context,
    theme: &mut AppTheme,
    open: &mut bool,
    project_theme: Option<&AppTheme>,
) -> ThemeWindowResult {
    if !*open {
        return ThemeWindowResult::default();
    }

    let mut changed = false;
    let mut export = false;
    let mut import = false;
    let mut window_open = *open;

    egui::Window::new("🎨 Тема")
        .id(egui::Id::new("theme_window"))
        .open(&mut window_open)
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.add_space(2.0);
            ui.label(
                RichText::new("ПРЕСЕТЫ")
                    .size(10.5)
                    .color(theme.muted_color())
                    .strong(),
            );
            ui.add_space(4.0);

            let presets = AppTheme::presets();
            for pair in presets.chunks(2) {
                ui.horizontal(|ui| {
                    for (name, preset) in pair {
                        let selected = theme == preset;
                        if preset_card(ui, name, preset, selected).clicked() {
                            *theme = preset.clone();
                            changed = true;
                        }
                    }
                });
                ui.add_space(2.0);
            }

            let preset_label = match theme.preset_name() {
                Some(name) => format!("Активный пресет: {name}"),
                None => "Пользовательская тема".to_owned(),
            };
            ui.label(
                RichText::new(preset_label)
                    .size(10.0)
                    .color(theme.muted_color()),
            );

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                RichText::new("ЦВЕТА ИНТЕРФЕЙСА")
                    .size(10.5)
                    .color(theme.muted_color())
                    .strong(),
            );
            ui.add_space(3.0);

            egui::Grid::new("theme_colors")
                .num_columns(3)
                .spacing([10.0, 7.0])
                .show(ui, |ui| {
                    changed |= color_row(ui, "Фон холста", &mut theme.canvas_bg);
                    ui.end_row();
                    changed |= color_row(ui, "Фон панелей", &mut theme.panel_bg);
                    ui.end_row();
                    changed |= color_row(ui, "Кнопки", &mut theme.button_bg);
                    ui.end_row();
                    changed |= color_row(ui, "Поля ввода", &mut theme.input_bg);
                    ui.end_row();
                    changed |= color_row(ui, "Текст", &mut theme.text);
                    ui.end_row();
                    changed |= color_row(ui, "Вторичный текст", &mut theme.text_muted);
                    ui.end_row();
                    changed |= color_row(ui, "Акцент", &mut theme.accent);
                    ui.end_row();
                });

            ui.add_space(4.0);
            let slider = ui.add(
                egui::Slider::new(&mut theme.button_radius, 0.0..=16.0)
                    .text("Скругление кнопок")
                    .suffix(" px"),
            );
            changed |= slider.changed();

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.button("↺ Сбросить").clicked() {
                    *theme = AppTheme::default();
                    changed = true;
                }

                match project_theme {
                    Some(project_theme) => {
                        if ui.button("Применить тему проекта").clicked() {
                            *theme = project_theme.clone();
                            changed = true;
                        }
                    }
                    None => {
                        ui.add_enabled(false, egui::Button::new("Применить тему проекта"))
                            .on_disabled_hover_text(
                                "Тема проекта появится после открытия .modforge",
                            );
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("↓ Экспорт темы").clicked() {
                    export = true;
                }
                if ui.button("↑ Импорт темы").clicked() {
                    import = true;
                }
            });

            ui.add_space(6.0);
            ui.label(
                RichText::new("Тема автоматически сохраняется в theme.json рядом с приложением.")
                    .size(10.5)
                    .color(theme.muted_color()),
            );
        });

    *open = window_open;
    ThemeWindowResult {
        changed,
        export,
        import,
    }
}

fn color_row(ui: &mut Ui, label: &str, value: &mut [u8; 4]) -> bool {
    ui.label(label);
    let mut color = AppTheme::rgba(*value);
    let response = ui.color_edit_button_srgba(&mut color);
    let changed = response.changed();
    if changed {
        *value = [color.r(), color.g(), color.b(), color.a()];
    }
    ui.monospace(
        RichText::new(format!(
            "#{:02X}{:02X}{:02X}  {}%",
            value[0],
            value[1],
            value[2],
            (value[3] as f32 / 255.0 * 100.0).round() as u8
        ))
        .size(10.5)
        .color(AppTheme::rgba(*value).gamma_multiply(0.95)),
    );
    changed
}

fn preset_card(ui: &mut Ui, name: &str, preset: &AppTheme, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(186.0, 62.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if response.hovered() {
            blend(preset.panel_color(), preset.accent_color(), 0.12)
        } else {
            preset.panel_color()
        };
        let stroke_color = if selected {
            preset.accent_color()
        } else {
            blend(preset.panel_color(), preset.text_color(), 0.18)
        };
        painter.rect(
            rect,
            Rounding::same(6.0),
            fill,
            Stroke::new(if selected { 1.6_f32 } else { 1.0_f32 }, stroke_color),
        );

        painter.text(
            pos2(rect.left() + 10.0, rect.top() + 8.0),
            Align2::LEFT_TOP,
            name,
            FontId::new(12.5, FontFamily::Proportional),
            preset.text_color(),
        );

        let swatches = [
            preset.canvas_color(),
            preset.panel_color(),
            preset.accent_color(),
            AppTheme::rgba(preset.button_bg),
        ];
        for (index, color) in swatches.into_iter().enumerate() {
            let swatch = egui::Rect::from_min_size(
                pos2(
                    rect.left() + 10.0 + index as f32 * 18.0,
                    rect.bottom() - 22.0,
                ),
                vec2(13.0, 12.0),
            );
            painter.rect(
                swatch,
                Rounding::same(2.0),
                color,
                Stroke::new(1.0_f32, blend(color, preset.text_color(), 0.25)),
            );
        }

        if selected {
            painter.circle_filled(
                pos2(rect.right() - 12.0, rect.top() + 12.0),
                3.2,
                preset.accent_color(),
            );
        }
    }
    response.on_hover_text(format!("Применить пресет «{name}»"))
}
