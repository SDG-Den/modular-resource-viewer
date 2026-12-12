use std::fs;
use std::path::Path;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

/// Top-level configuration file.
///
/// All scalar fields accept either their native JSON type or a string, so
/// `"gridwidth": 16` and `"gridwidth": "16"` are equivalent.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// Optional path to a theme file, resolved relative to this config file.
    #[serde(default)]
    pub theme: Option<String>,

    /// Number of grid columns.
    #[serde(default = "default_gridwidth", deserialize_with = "de_u32")]
    pub gridwidth: u32,

    /// Number of grid rows.
    #[serde(default = "default_gridheight", deserialize_with = "de_u32")]
    pub gridheight: u32,

    /// Open the window borderless-fullscreen.
    #[serde(default = "default_true", deserialize_with = "de_bool")]
    pub fullscreen: bool,

    /// Zero-based index of the monitor to open on (winit `available_monitors()` order).
    #[serde(default, deserialize_with = "de_opt_u32")]
    pub monitor: Option<u32>,

    /// Seconds between command runs.
    #[serde(default = "default_updaterate", deserialize_with = "de_f64")]
    pub updaterate: f64,

    /// Per-command timeout in seconds. Defaults to `max(updaterate, 2)`.
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub timeout: Option<f64>,

    /// Gap between grid cells, in points.
    #[serde(default = "default_gap", deserialize_with = "de_f64")]
    pub gap: f64,

    /// Modules to display.
    #[serde(default)]
    pub modules: Vec<ModuleConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: None,
            gridwidth: default_gridwidth(),
            gridheight: default_gridheight(),
            fullscreen: true,
            monitor: None,
            updaterate: default_updaterate(),
            timeout: None,
            gap: default_gap(),
            modules: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read config {}: {e}", path.display()))?;
        let mut config: Self = serde_json::from_str(&text)
            .map_err(|e| format!("invalid config {}: {e}", path.display()))?;

        config.gridwidth = config.gridwidth.clamp(1, 256);
        config.gridheight = config.gridheight.clamp(1, 256);
        config.updaterate = config.updaterate.clamp(0.1, 3600.0);
        config.timeout = config
            .timeout
            .map(|t| t.clamp(0.1, 3600.0))
            .or(Some(config.updaterate.max(2.0)));
        config.gap = config.gap.clamp(0.0, 128.0);

        Ok(config)
    }

    pub fn viewport(&self) -> egui::ViewportBuilder {
        let mut viewport = egui::ViewportBuilder::default()
            .with_title("modular-resource-viewer")
            .with_app_id("modular-resource-viewer")
            .with_inner_size([1280.0, 720.0])
            .with_fullscreen(self.fullscreen);

        if let Some(monitor) = self.monitor {
            viewport = viewport.with_monitor(monitor as usize);
        }

        viewport
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleKind {
    Speedometer,
    Meter,
    Graph,
    Value,
    Raw,
    Log,
    Bool,
    Switch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReturnType {
    #[default]
    Float,
    Int,
    Bool,
    String,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GraphVariant {
    #[default]
    Line,
    Bar,
}

/// One module in the `modules` array.
#[derive(Debug, Clone, Deserialize)]
pub struct ModuleConfig {
    /// Module renderer; the only required field besides `command`.
    #[serde(rename = "type")]
    pub kind: ModuleKind,

    /// Optional heading drawn at the top of the cell.
    #[serde(default)]
    pub title: Option<String>,

    /// Shell command whose stdout/exit code supplies the value.
    pub command: String,

    /// How to parse the command output.
    #[serde(default)]
    pub returntype: ReturnType,

    /// Unit/formatting hint. It is not a conversion; it only affects display.
    #[serde(default)]
    pub displaytype: Option<String>,

    /// Top-left grid cell as `"x,y"`, zero-based.
    #[serde(default = "default_gridpos")]
    pub gridpos: String,

    /// Size in grid cells as `"w,h"`.
    #[serde(default = "default_gridsize")]
    pub gridsize: String,

    /// Value at which the module switches to the theme's warning color.
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub warnlevel: Option<f64>,

    /// Value at which the module switches to the theme's critical color.
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub critlevel: Option<f64>,

    /// Meter fill direction.
    #[serde(default)]
    pub direction: Option<Direction>,

    /// Lower bound for speedometer/meter/graph scaling.
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub min: Option<f64>,

    /// Upper bound. `0`/missing/`<= min` means automatic scaling.
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub max: Option<f64>,

    /// Graph style.
    #[serde(default)]
    pub variant: Option<GraphVariant>,

    /// Number of graph samples to retain.
    #[serde(default, deserialize_with = "de_opt_u32")]
    pub history: Option<u32>,

    /// Switch module's value-to-style lookup table.
    #[serde(default)]
    pub states: Vec<SwitchState>,

    /// Optional action for clicking the module body itself. The small RUN
    /// button always runs the module command; this controls the rest of the
    /// cell.
    #[serde(default)]
    pub onclick: Option<OnClick>,
}

/// What clicking a module body does.
///
/// String form: `"none"` or `"run"`.
/// Object form: `{ "command": "some shell command" }` for a fire-and-forget
/// action whose output is ignored.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum OnClick {
    Mode(OnClickMode),
    Exec(OnClickExec),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnClickMode {
    None,
    Run,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OnClickExec {
    pub command: String,
}

impl OnClick {
    pub fn is_enabled(&self) -> bool {
        match self {
            Self::Mode(OnClickMode::None) => false,
            Self::Mode(OnClickMode::Run) => true,
            Self::Exec(exec) => !exec.command.trim().is_empty(),
        }
    }
}

impl ModuleConfig {
    pub fn grid_rect(&self, columns: u32, rows: u32) -> GridRect {
        let (x, y) = parse_pair(&self.gridpos, (0, 0));
        let (w, h) = parse_pair(&self.gridsize, (1, 1));

        let x = x.min(columns.saturating_sub(1));
        let y = y.min(rows.saturating_sub(1));
        let w = w.max(1).min(columns.saturating_sub(x).max(1));
        let h = h.max(1).min(rows.saturating_sub(y).max(1));

        GridRect { x, y, w, h }
    }

    pub fn history_len(&self) -> usize {
        self.history.unwrap_or(60).clamp(2, 10_000) as usize
    }

    pub fn is_percent(&self) -> bool {
        self.displaytype
            .as_deref()
            .map(|d| d.trim().eq_ignore_ascii_case("percent") || d.trim() == "%")
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GridRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// A single mapping in a `switch` module.
#[derive(Debug, Clone, Deserialize)]
pub struct SwitchState {
    /// Value (or exit code, for `returntype: "exit"`) to match.
    #[serde(rename = "match")]
    pub match_value: serde_json::Value,

    /// Color name from the theme, or a hex color.
    pub color: String,

    /// Text drawn over the color. Defaults to the matched value.
    #[serde(default)]
    pub text: Option<String>,
}

impl SwitchState {
    pub fn matches(&self, raw: &str, exit: Option<i32>) -> bool {
        match &self.match_value {
            serde_json::Value::String(expected) => expected.trim() == raw.trim(),
            serde_json::Value::Number(expected) => {
                if let (Some(expected), Some(actual)) = (expected.as_i64(), exit) {
                    if expected == actual as i64 {
                        return true;
                    }
                }
                if let Some(expected) = expected.as_f64() {
                    return raw
                        .trim()
                        .parse::<f64>()
                        .map(|actual| (actual - expected).abs() < f64::EPSILON)
                        .unwrap_or(false);
                }
                expected.to_string() == raw.trim()
            }
            serde_json::Value::Bool(expected) => {
                raw.trim().eq_ignore_ascii_case(&expected.to_string())
            }
            serde_json::Value::Null => raw.trim().is_empty(),
            _ => false,
        }
    }
}

fn parse_pair(value: &str, default: (u32, u32)) -> (u32, u32) {
    let mut parts = value.split(',');
    let x = parts.next().and_then(|v| v.trim().parse().ok());
    let y = parts.next().and_then(|v| v.trim().parse().ok());
    match (x, y) {
        (Some(x), Some(y)) => (x, y),
        _ => default,
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NumOrStr {
    Num(f64),
    Str(String),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum BoolOrStr {
    Bool(bool),
    Num(f64),
    Str(String),
}

fn de_u32<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    match NumOrStr::deserialize(deserializer)? {
        NumOrStr::Num(n) if n.is_finite() && n >= 0.0 => Ok(n.round() as u32),
        NumOrStr::Num(_) => Err(D::Error::custom("expected a non-negative integer")),
        NumOrStr::Str(s) => s
            .trim()
            .parse()
            .map_err(|_| D::Error::custom(format!("expected an integer, got {s:?}"))),
    }
}

fn de_opt_u32<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    let value = Option::<NumOrStr>::deserialize(deserializer)?;
    match value {
        None => Ok(None),
        Some(NumOrStr::Num(n)) if n.is_finite() && n >= 0.0 => Ok(Some(n.round() as u32)),
        Some(NumOrStr::Num(_)) => Err(D::Error::custom("expected a non-negative integer")),
        Some(NumOrStr::Str(s)) if s.trim().is_empty() => Ok(None),
        Some(NumOrStr::Str(s)) => s
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| D::Error::custom(format!("expected an integer, got {s:?}"))),
    }
}

fn de_f64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    match NumOrStr::deserialize(deserializer)? {
        NumOrStr::Num(n) => Ok(n),
        NumOrStr::Str(s) => s
            .trim()
            .parse()
            .map_err(|_| D::Error::custom(format!("expected a number, got {s:?}"))),
    }
}

fn de_opt_f64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    let value = Option::<NumOrStr>::deserialize(deserializer)?;
    match value {
        None => Ok(None),
        Some(NumOrStr::Num(n)) => Ok(Some(n)),
        Some(NumOrStr::Str(s)) if s.trim().is_empty() => Ok(None),
        Some(NumOrStr::Str(s)) => s
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| D::Error::custom(format!("expected a number, got {s:?}"))),
    }
}

fn de_bool<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    match BoolOrStr::deserialize(deserializer)? {
        BoolOrStr::Bool(b) => Ok(b),
        BoolOrStr::Num(n) => Ok(n != 0.0),
        BoolOrStr::Str(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Ok(true),
            "false" | "0" | "no" | "off" | "" => Ok(false),
            _ => Err(D::Error::custom(format!("expected a boolean, got {s:?}"))),
        },
    }
}

fn default_gridwidth() -> u32 {
    16
}
fn default_gridheight() -> u32 {
    9
}
fn default_updaterate() -> f64 {
    2.0
}
fn default_gap() -> f64 {
    8.0
}
fn default_true() -> bool {
    true
}
fn default_gridpos() -> String {
    "0,0".to_string()
}
fn default_gridsize() -> String {
    "1,1".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_example_config() {
        let config: Config =
            serde_json::from_str(include_str!("../test.json")).expect("test.json should parse");
        assert_eq!(config.gridwidth, 16);
        assert_eq!(config.gridheight, 9);
        assert!(config.fullscreen);
        assert_eq!(config.modules.len(), 2);
        assert_eq!(config.modules[0].kind, ModuleKind::Speedometer);
        assert_eq!(config.modules[1].kind, ModuleKind::Meter);
        assert_eq!(config.modules[1].grid_rect(16, 9).w, 5);
        assert!(matches!(
            config.modules[0].onclick,
            Some(OnClick::Mode(OnClickMode::Run))
        ));
    }

    #[test]
    fn parses_onclick_exec() {
        let config: Config = serde_json::from_str(
            r#"{
                "modules": [{
                    "type": "value",
                    "command": "echo static",
                    "onclick": { "command": "notify-send hello" }
                }]
            }"#,
        )
        .unwrap();

        match &config.modules[0].onclick {
            Some(OnClick::Exec(exec)) => assert_eq!(exec.command, "notify-send hello"),
            other => panic!("unexpected onclick: {other:?}"),
        }
    }

    #[test]
    fn parses_the_full_example() {
        let config: Config = serde_json::from_str(include_str!("../examples/full.json"))
            .expect("examples/full.json should parse");
        assert_eq!(config.modules.len(), 9);
        assert_eq!(config.modules[5].states.len(), 6);
    }

    #[test]
    fn parses_strings_and_numbers() {
        let config: Config = serde_json::from_str(
            r#"{ "gridwidth": "12", "fullscreen": "false", "updaterate": 3, "modules": [] }"#,
        )
        .unwrap();
        assert_eq!(config.gridwidth, 12);
        assert!(!config.fullscreen);
        assert_eq!(config.updaterate, 3.0);
    }
}
