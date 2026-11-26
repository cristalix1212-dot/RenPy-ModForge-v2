#![windows_subsystem = "windows"]

mod app;
mod editor;
mod generator;
mod io;
mod model;
mod player;
mod renpy_import;
mod theme;
mod translit;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        .init();

    let theme = theme::AppTheme::load_from_disk();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RenPy ModForge")
            .with_inner_size([1460.0, 920.0])
            .with_min_inner_size([1180.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RenPy ModForge",
        native_options,
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            theme.apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(theme)))
        }),
    )
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "dejavu-sans".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")),
    );
    fonts.font_data.insert(
        "dejavu-sans-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/DejaVuSans-Bold.ttf")),
    );

    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "dejavu-sans".to_owned());
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        family.insert(0, "dejavu-sans".to_owned());
    }
    if let Some(family) = fonts.families.get(&egui::FontFamily::Proportional).cloned() {
        let mut display = Vec::with_capacity(family.len() + 1);
        display.push("dejavu-sans-bold".to_owned());
        for name in family {
            if name != "dejavu-sans" && name != "dejavu-sans-bold" {
                display.push(name);
            }
        }
        fonts.families.insert(theme::display_family(), display);
    }

    ctx.set_fonts(fonts);
}
