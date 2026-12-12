mod app;
mod command;
mod config;
mod layout;
mod modules;
mod runner;
mod theme;

use std::path::{Path, PathBuf};

use config::Config;
use theme::Theme;

fn main() -> eframe::Result {
    let Some(config_path) = find_config_path() else {
        eprintln!(
            "usage: modular-resource-viewer [config.json]\n\
             \n\
             No configuration file was given and none was found at:\n\
             \x20 $XDG_CONFIG_HOME/modular-resource-viewer/config.json\n\
             \x20 $HOME/.config/modular-resource-viewer/config.json\n\
             \x20 ./config.json\n\
             \x20 ./test.json"
        );
        std::process::exit(2);
    };

    let config = match Config::load(&config_path) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let theme = Theme::load(&config_path, config.theme.as_deref());
    let options = eframe::NativeOptions {
        viewport: config.viewport(),
        ..Default::default()
    };

    eframe::run_native(
        "modular-resource-viewer",
        options,
        Box::new(move |cc| Ok(Box::new(app::ViewerApp::new(cc, config, theme)))),
    )
}

fn find_config_path() -> Option<PathBuf> {
    if let Some(argument) = std::env::args().nth(1) {
        if argument == "-h" || argument == "--help" {
            println!("usage: modular-resource-viewer [config.json]");
            std::process::exit(0);
        }
        return Some(PathBuf::from(argument));
    }

    let mut candidates = Vec::new();

    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        candidates.push(
            Path::new(&xdg)
                .join("modular-resource-viewer")
                .join("config.json"),
        );
    }
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(
            Path::new(&home)
                .join(".config")
                .join("modular-resource-viewer")
                .join("config.json"),
        );
    }
    candidates.push(PathBuf::from("config.json"));
    candidates.push(PathBuf::from("test.json"));

    candidates.into_iter().find(|path| path.exists())
}
