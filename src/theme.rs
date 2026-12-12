use std::fs;
use std::path::{Path, PathBuf};

use egui::Color32;
use serde_json::Value;

/// Resolved colors used by every module.
#[derive(Debug, Clone)]
pub struct Theme {
    pub background: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub crit: Color32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: Color32::from_rgb(0x1d, 0x20, 0x21),
            surface: Color32::from_rgb(0x28, 0x28, 0x28),
            border: Color32::from_rgb(0x3c, 0x38, 0x36),
            text: Color32::from_rgb(0xeb, 0xdb, 0xb2),
            muted: Color32::from_rgb(0x92, 0x83, 0x74),
            accent: Color32::from_rgb(0x83, 0xa5, 0x98),
            ok: Color32::from_rgb(0xb8, 0xbb, 0x26),
            warn: Color32::from_rgb(0xfa, 0xbd, 0x2f),
            crit: Color32::from_rgb(0xfb, 0x49, 0x34),
        }
    }
}

impl Theme {
    /// Load `theme` (relative to the config file) or fall back to
    /// `theme.json` next to the config, then to the built-in palette.
    pub fn load(config_path: &Path, theme: Option<&str>) -> Self {
        let path = theme.map(|p| resolve_relative(config_path, p)).or_else(|| {
            let candidate = config_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("theme.json");
            candidate.exists().then_some(candidate)
        });

        let Some(path) = path else {
            return Self::default();
        };

        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("theme: cannot read {}: {err}", path.display());
                return Self::default();
            }
        };

        let root: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(err) => {
                eprintln!("theme: invalid JSON in {}: {err}", path.display());
                return Self::default();
            }
        };

        let mut theme = Self::default();

        if let Some(color) = find_color(&root, &["background", "bg", "base00"]) {
            theme.background = color;
        }
        if let Some(color) = find_color(&root, &["surface", "panel", "base01"]) {
            theme.surface = color;
        }
        if let Some(color) = find_color(&root, &["border", "base02"]) {
            theme.border = color;
        }
        if let Some(color) = find_color(&root, &["text", "foreground", "fg", "base05"]) {
            theme.text = color;
        }
        if let Some(color) = find_color(&root, &["muted", "dim", "base03"]) {
            theme.muted = color;
        }
        if let Some(color) = find_color(&root, &["accent", "base0d"]) {
            theme.accent = color;
        }
        if let Some(color) = find_color(&root, &["ok", "green", "good", "base0b"]) {
            theme.ok = color;
        }
        if let Some(color) = find_color(&root, &["warn", "yellow", "warning", "base0a"]) {
            theme.warn = color;
        }
        if let Some(color) = find_color(&root, &["crit", "red", "critical", "error", "base08"]) {
            theme.crit = color;
        }

        theme
    }

    /// Resolve a theme role name or a hex color.
    pub fn resolve(&self, value: &str) -> Color32 {
        match value.trim().to_ascii_lowercase().as_str() {
            "background" | "bg" => self.background,
            "surface" | "panel" => self.surface,
            "border" => self.border,
            "text" | "foreground" | "fg" => self.text,
            "muted" | "dim" => self.muted,
            "accent" => self.accent,
            "ok" | "green" | "good" => self.ok,
            "warn" | "yellow" | "warning" => self.warn,
            "crit" | "red" | "critical" | "error" => self.crit,
            _ => parse_color(value).unwrap_or(self.accent),
        }
    }

    /// Accent, shading to warning/critical when thresholds are crossed.
    pub fn level_color(&self, value: f64, warn: Option<f64>, crit: Option<f64>) -> Color32 {
        if crit.is_some_and(|limit| value >= limit) {
            self.crit
        } else if warn.is_some_and(|limit| value >= limit) {
            self.warn
        } else {
            self.accent
        }
    }

    /// Pick a readable text color over an arbitrary fill.
    pub fn contrast_text(&self, fill: Color32) -> Color32 {
        let luminance = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
        if luminance > 150.0 {
            self.background
        } else {
            self.text
        }
    }
}

fn resolve_relative(config_path: &Path, theme: &str) -> PathBuf {
    let path = PathBuf::from(theme);
    if path.is_absolute() {
        path
    } else {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(path)
    }
}

fn find_color(root: &Value, keys: &[&str]) -> Option<Color32> {
    keys.iter()
        .find_map(|key| find_string(root, key))
        .and_then(|value| parse_color(&value))
}

fn find_string(root: &Value, key: &str) -> Option<String> {
    let containers = [
        Some(root),
        root.get("palette"),
        root.get("colors"),
        root.get("base16"),
    ];

    for container in containers.into_iter().flatten() {
        let Some(object) = container.as_object() else {
            continue;
        };
        for (name, value) in object {
            if name.eq_ignore_ascii_case(key) {
                if let Value::String(value) = value {
                    return Some(value.clone());
                }
            }
        }
    }

    None
}

/// Parse `#rgb`, `#rgba`, `#rrggbb`, or `#rrggbbaa`.
pub fn parse_color(value: &str) -> Option<Color32> {
    let hex = value.trim().trim_start_matches('#');

    let nibble = |index: usize| -> Option<u8> {
        let digit = hex.as_bytes().get(index).copied()? as char;
        digit.to_digit(16).map(|digit| digit as u8)
    };

    let (r, g, b, a) = match hex.len() {
        3 => (nibble(0)? * 17, nibble(1)? * 17, nibble(2)? * 17, 255),
        4 => (
            nibble(0)? * 17,
            nibble(1)? * 17,
            nibble(2)? * 17,
            nibble(3)? * 17,
        ),
        6 => (
            nibble(0)? * 16 + nibble(1)?,
            nibble(2)? * 16 + nibble(3)?,
            nibble(4)? * 16 + nibble(5)?,
            255,
        ),
        8 => (
            nibble(0)? * 16 + nibble(1)?,
            nibble(2)? * 16 + nibble(3)?,
            nibble(4)? * 16 + nibble(5)?,
            nibble(6)? * 16 + nibble(7)?,
        ),
        _ => return None,
    };

    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colors() {
        assert_eq!(parse_color("#ff0000"), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(parse_color("f00"), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(
            parse_color("#00000080"),
            Some(Color32::from_rgba_unmultiplied(0, 0, 0, 128))
        );
        assert_eq!(parse_color("nope"), None);
    }

    #[test]
    fn finds_base16_keys_case_insensitively() {
        let root = serde_json::json!({
            "palette": { "base0D": "#123456", "base00": "#000000" }
        });
        assert_eq!(
            find_color(&root, &["accent", "base0d"]),
            Some(Color32::from_rgb(0x12, 0x34, 0x56))
        );
        assert_eq!(
            find_color(&root, &["background", "base00"]),
            Some(Color32::from_rgb(0, 0, 0))
        );
    }

    #[test]
    fn base16_roles_resolve() {
        let theme = Theme {
            background: Color32::from_rgb(1, 2, 3),
            ..Theme::default()
        };
        assert_eq!(theme.resolve("background"), Color32::from_rgb(1, 2, 3));
    }
}
