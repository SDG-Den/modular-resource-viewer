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

const NO_CONFIG_MESSAGE: &str = "You launched modular-resource-viewer without a config!\n\nPlace a config in ~/.config/modular-resource-viewer or launch the program with a specific config.";

fn main() -> eframe::Result {
    let (config, theme, notice) = match find_config_path() {
        Some(config_path) => {
            let config = match Config::load(&config_path) {
                Ok(config) => config,
                Err(err) => {
                    eprintln!("{err}");
                    std::process::exit(1);
                }
            };
            let theme = Theme::load(&config_path, config.theme.as_deref());
            (config, theme, None)
        }
        None => (Config::default(), Theme::default(), Some(NO_CONFIG_MESSAGE)),
    };

    let options = eframe::NativeOptions {
        viewport: config.viewport(),
        ..Default::default()
    };

    eframe::run_native(
        "modular-resource-viewer",
        options,
        Box::new(move |cc| Ok(Box::new(app::ViewerApp::new(cc, config, theme, notice)))),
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

    let config_dirs = std::env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".to_string());
    for dir in config_dirs.split(':').filter(|dir| !dir.is_empty()) {
        candidates.push(
            Path::new(dir)
                .join("modular-resource-viewer")
                .join("config.json"),
        );
    }

    candidates.push(PathBuf::from(
        "/usr/share/modular-resource-viewer/config.json",
    ));
    candidates.push(PathBuf::from("config.json"));
    candidates.push(PathBuf::from("test.json"));

    candidates.into_iter().find(|path| path.exists())
}
