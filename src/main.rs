#![windows_subsystem = "windows"]

mod app;
mod editor;
mod generator;
mod io;
mod model;
mod packager;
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

    if let Some(index) = std::env::args().position(|arg| arg == "--pack") {
        let args: Vec<String> = std::env::args().collect();
        let Some(source) = args.get(index + 1) else {
            eprintln!("usage: renpy-modforge --pack <project.modforge|renpy-dir> <game.exe>");
            std::process::exit(2);
        };
        let Some(destination) = args.get(index + 2) else {
            eprintln!("usage: renpy-modforge --pack <project.modforge|renpy-dir> <game.exe>");
            std::process::exit(2);
        };
        let source = std::path::PathBuf::from(source);
        let destination = std::path::PathBuf::from(destination);
        let result = packager::build_from_path(&source, &destination);
        let log_path = destination.with_extension("build.log");
        let message = match &result {
            Ok(report) => format!(
                "OK\n{}\n{} bytes\n{} assets\n{} steps\n",
                report.path.display(),
                report.bytes,
                report.assets,
                report.steps
            ),
            Err(err) => format!("ERROR\n{err}\n"),
        };
        let _ = std::fs::write(&log_path, message);
        if let Err(err) = result {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let embedded = packager::load_embedded_project();
    let (theme, title, game_mode) = if let Some((project, _, _)) = &embedded {
        (project.theme.clone(), project.name.clone(), true)
    } else {
        (
            theme::AppTheme::load_from_disk(),
            "RenPy ModForge".to_owned(),
            false,
        )
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&title)
            .with_inner_size(if game_mode {
                [1600.0, 1000.0]
            } else {
                [1460.0, 920.0]
            })
            .with_min_inner_size(if game_mode {
                [960.0, 600.0]
            } else {
                [1180.0, 720.0]
            })
            .with_maximized(game_mode),
        ..Default::default()
    };

    eframe::run_native(
        &title,
        native_options,
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            theme.apply(&cc.egui_ctx);
            match embedded {
                Some((project, sources, _dir)) => {
                    Ok(Box::new(app::App::new_game(theme, project, sources)))
                }
                None => Ok(Box::new(app::App::new(theme))),
            }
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
