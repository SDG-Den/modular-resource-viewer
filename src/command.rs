use std::io::Read;
use std::process::{Command, Stdio};
use std::time::Duration;

use wait_timeout::ChildExt;

use crate::config::{ModuleConfig, ModuleKind, ReturnType};

#[derive(Debug, Clone)]
pub enum Value {
    Float(f64),
    Int(i64),
    Bool(bool),
    Text(String),
    Error(String),
}

impl Value {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Float(value) => Some(*value),
            Self::Int(value) => Some(*value as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Int(value) => Some(*value != 0),
            Self::Float(value) => Some(*value != 0.0),
            Self::Text(value) => parse_bool(value).ok(),
            Self::Error(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub value: Value,
    pub raw: String,
    pub stderr: String,
    pub exit: Option<i32>,
}

impl Outcome {
    pub fn error_message(&self) -> Option<String> {
        let Value::Error(message) = &self.value else {
            return None;
        };

        let mut message = message.clone();
        if !self.stderr.is_empty() {
            message.push_str(": ");
            message.push_str(self.stderr.lines().next().unwrap_or(""));
        } else if let Some(code) = self.exit {
            if code != 0 {
                message.push_str(&format!(" (exit {code})"));
            }
        }
        Some(message)
    }

    /// A useful message for a failed command, even when its returntype parsed
    /// successfully (for example, a string module with empty stdout).
    pub fn failure_message(&self) -> Option<String> {
        if let Some(message) = self.error_message() {
            return Some(message);
        }
        if !self.stderr.is_empty() {
            return Some(self.stderr.lines().next().unwrap_or("").to_string());
        }
        match self.exit {
            Some(code) if code != 0 => Some(format!("exit {code}")),
            _ => None,
        }
    }

    pub fn raw_or_stderr(&self) -> String {
        if self.raw.trim().is_empty() {
            self.stderr.clone()
        } else {
            self.raw.clone()
        }
    }

    pub fn switch_key(&self) -> String {
        if !self.raw.trim().is_empty() {
            self.raw.trim().to_string()
        } else if let Some(code) = self.exit {
            code.to_string()
        } else {
            String::new()
        }
    }
}

/// Launch a click action without collecting its output. The process is
/// detached from the poll cycle and continues independently.
pub fn run_click_action(command: &str) {
    match Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            // Reap the action when it exits without blocking the poll thread.
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(err) => eprintln!("onclick action failed to start: {err}"),
    }
}

pub fn run_module(module: &ModuleConfig, timeout: Duration) -> Outcome {
    let mut child = match Command::new("sh")
        .arg("-c")
        .arg(&module.command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            return Outcome {
                value: Value::Error(format!("cannot run command: {err}")),
                raw: String::new(),
                stderr: String::new(),
                exit: None,
            };
        }
    };

    let status = match child.wait_timeout(timeout) {
        Ok(Some(status)) => status,
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            return Outcome {
                value: Value::Error(format!("timed out after {:.1}s", timeout.as_secs_f64())),
                raw: String::new(),
                stderr: String::new(),
                exit: None,
            };
        }
        Err(err) => {
            let _ = child.kill();
            let _ = child.wait();
            return Outcome {
                value: Value::Error(format!("cannot wait for command: {err}")),
                raw: String::new(),
                stderr: String::new(),
                exit: None,
            };
        }
    };

    let mut stdout = Vec::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_end(&mut stdout);
    }

    let mut stderr = Vec::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_end(&mut stderr);
    }

    let raw = String::from_utf8_lossy(&stdout).trim_end().to_string();
    let stderr = String::from_utf8_lossy(&stderr).trim().to_string();
    let value = parse_value(module, &raw, status.code());

    Outcome {
        value,
        raw,
        stderr,
        exit: status.code(),
    }
}

fn parse_value(module: &ModuleConfig, raw: &str, exit: Option<i32>) -> Value {
    let text_fallback = matches!(
        module.kind,
        ModuleKind::Raw | ModuleKind::Log | ModuleKind::Switch
    );

    let parsed = match module.returntype {
        ReturnType::Float => parse_number(raw, false),
        ReturnType::Int => parse_number(raw, true),
        ReturnType::Bool => parse_bool(raw).map(Value::Bool),
        ReturnType::String => Ok(Value::Text(raw.to_string())),
        ReturnType::Exit => Ok(Value::Int(exit.unwrap_or(-1) as i64)),
    };

    match parsed {
        Ok(value) => value,
        Err(_) if text_fallback => Value::Text(raw.to_string()),
        Err(err) => Value::Error(err),
    }
}

fn parse_number(raw: &str, integer: bool) -> Result<Value, String> {
    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        if integer {
            if let Ok(value) = trimmed.parse::<i64>() {
                return Ok(Value::Int(value));
            }
        } else if let Ok(value) = trimmed.parse::<f64>() {
            return Ok(Value::Float(value));
        }
    }

    // Commands often print a label and then the value. Try the last non-empty
    // line before giving up.
    if let Some(line) = trimmed.lines().rev().find(|line| !line.trim().is_empty()) {
        let line = line.trim();
        if integer {
            if let Ok(value) = line.parse::<i64>() {
                return Ok(Value::Int(value));
            }
        } else if let Ok(value) = line.parse::<f64>() {
            return Ok(Value::Float(value));
        }
    }

    Err(format!(
        "expected {} output",
        if integer { "integer" } else { "number" }
    ))
}

pub fn parse_bool(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err("expected a boolean (true/false, 1/0, yes/no, on/off)".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ModuleConfig, ModuleKind, ReturnType};

    fn module(return_type: ReturnType) -> ModuleConfig {
        ModuleConfig {
            kind: ModuleKind::Value,
            title: None,
            command: String::new(),
            returntype: return_type,
            displaytype: None,
            gridpos: "0,0".into(),
            gridsize: "1,1".into(),
            warnlevel: None,
            critlevel: None,
            direction: None,
            min: None,
            max: None,
            variant: None,
            history: None,
            states: Vec::new(),
            onclick: None,
        }
    }

    #[test]
    fn parses_last_line() {
        let module = module(ReturnType::Float);
        match parse_value(&module, "total:\n12.5\n", None) {
            Value::Float(value) => assert_eq!(value, 12.5),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn parses_bools() {
        assert!(parse_bool("YES").unwrap());
        assert!(!parse_bool("off").unwrap());
    }
}
