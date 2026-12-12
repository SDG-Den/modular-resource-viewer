use std::collections::VecDeque;

use eframe::egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke,
    StrokeKind, Vec2,
};

use crate::command::{Outcome, Value};
use crate::config::{Direction, GraphVariant, ModuleConfig, ModuleKind};
use crate::theme::Theme;

pub struct Runtime {
    pub outcome: Option<Outcome>,
    history: VecDeque<f64>,
    seen_min: f64,
    seen_max: f64,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            outcome: None,
            history: VecDeque::new(),
            seen_min: f64::INFINITY,
            seen_max: f64::NEG_INFINITY,
        }
    }
}

impl Runtime {
    pub fn apply(&mut self, outcome: Outcome, module: &ModuleConfig) {
        if let Some(value) = outcome.value.as_number() {
            self.seen_min = self.seen_min.min(value);
            self.seen_max = self.seen_max.max(value);

            if module.kind == ModuleKind::Graph {
                self.history.push_back(value);
                while self.history.len() > module.history_len() {
                    self.history.pop_front();
                }
            }
        }

        self.outcome = Some(outcome);
    }
}

pub fn draw(
    painter: &Painter,
    rect: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    painter.rect_filled(rect, CornerRadius::same(8), theme.surface);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme.border),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(10.0);
    let title_height = if module.title.is_some() { 22.0 } else { 0.0 };

    if let Some(title) = &module.title {
        painter.text(
            inner.left_top(),
            Align2::LEFT_TOP,
            title,
            FontId::proportional(15.0),
            theme.muted,
        );
    }

    let content = Rect::from_min_max(
        pos2(inner.left(), inner.top() + title_height),
        inner.right_bottom(),
    );

    if content.width() < 4.0 || content.height() < 4.0 {
        return;
    }

    match module.kind {
        ModuleKind::Speedometer => draw_speedometer(painter, content, module, theme, runtime),
        ModuleKind::Meter => draw_meter(painter, content, module, theme, runtime),
        ModuleKind::Graph => draw_graph(painter, content, module, theme, runtime),
        ModuleKind::Value => draw_value(painter, content, module, theme, runtime),
        ModuleKind::Raw => draw_raw(painter, content, theme, runtime),
        ModuleKind::Log => draw_log(painter, content, theme, runtime),
        ModuleKind::Bool => draw_bool(painter, content, theme, runtime),
        ModuleKind::Switch => draw_switch(painter, content, module, theme, runtime),
    }
}

fn draw_speedometer(
    painter: &Painter,
    content: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };
    if let Some(message) = outcome.error_message() {
        draw_error(painter, content, &message, theme);
        return;
    }
    let Some(value) = outcome.value.as_number() else {
        draw_error(painter, content, "expected a number", theme);
        return;
    };

    let (min, max) = explicit_bounds(module).unwrap_or((0.0, 100.0));
    let fraction = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let color = theme.level_color(value, module.warnlevel, module.critlevel);

    let diameter = content.width().min(content.height()) * 0.92;
    let outer_radius = diameter * 0.5;
    let thickness = (diameter * 0.075).clamp(4.0, 26.0);
    let radius = (outer_radius - thickness * 0.5).max(1.0);
    let center = content.center();

    let start = 135f32.to_radians();
    let sweep = 270f32.to_radians();
    draw_arc(
        painter,
        center,
        radius,
        thickness,
        start,
        sweep,
        dim(theme.muted, 90),
    );
    if fraction > 0.0 {
        draw_arc(
            painter,
            center,
            radius,
            thickness,
            start,
            sweep * fraction,
            color,
        );
    }

    let text = format_value(&outcome.value, module);
    let text_area = Rect::from_center_size(center, vec2(diameter * 0.7, diameter * 0.55));
    draw_fit_text(
        painter,
        text_area,
        &text,
        theme.contrast_text(theme.surface),
        diameter * 0.22,
        9.0,
        false,
    );
}

fn draw_meter(
    painter: &Painter,
    content: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };
    if let Some(message) = outcome.error_message() {
        draw_error(painter, content, &message, theme);
        return;
    }
    let Some(value) = outcome.value.as_number() else {
        draw_error(painter, content, "expected a number", theme);
        return;
    };

    let (min, max) = meter_bounds(module, runtime, value);
    let fraction = ((value - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let color = theme.level_color(value, module.warnlevel, module.critlevel);
    let direction = module.direction.unwrap_or_default();

    let track = match direction {
        Direction::Right | Direction::Left => Rect::from_center_size(
            content.center(),
            vec2(content.width(), content.height().clamp(10.0, 36.0)),
        ),
        Direction::Up | Direction::Down => Rect::from_center_size(
            content.center(),
            vec2(content.width().clamp(10.0, 36.0), content.height()),
        ),
    };

    let radius = CornerRadius::same(6);
    painter.rect_filled(track, radius, dim(theme.muted, 80));

    let fill = match direction {
        Direction::Right => {
            Rect::from_min_size(track.min, vec2(track.width() * fraction, track.height()))
        }
        Direction::Left => Rect::from_min_max(
            pos2(track.right() - track.width() * fraction, track.top()),
            track.right_bottom(),
        ),
        Direction::Up => Rect::from_min_max(
            pos2(track.left(), track.bottom() - track.height() * fraction),
            track.right_bottom(),
        ),
        Direction::Down => {
            Rect::from_min_size(track.min, vec2(track.width(), track.height() * fraction))
        }
    };

    if fill.width() > 0.5 && fill.height() > 0.5 {
        painter.rect_filled(fill, radius, color);
    }

    let text = format_value(&outcome.value, module);
    let text_color = if fraction >= 0.5 {
        theme.contrast_text(color)
    } else {
        theme.text
    };
    draw_fit_text(painter, track, &text, text_color, 22.0, 9.0, false);
}

fn draw_graph(
    painter: &Painter,
    content: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    if let Some(outcome) = &runtime.outcome {
        if outcome.value.as_number().is_none() && runtime.history.is_empty() {
            if let Some(message) = outcome.error_message() {
                draw_error(painter, content, &message, theme);
            } else {
                draw_waiting(painter, content, theme);
            }
            return;
        }
    }

    if runtime.history.is_empty() {
        draw_waiting(painter, content, theme);
        return;
    }

    let values: Vec<f64> = runtime.history.iter().copied().collect();
    let (min, max) = graph_bounds(module, runtime, &values);
    let span = (max - min).max(f64::EPSILON);

    let y_for = |value: f64| -> f32 {
        let normalized = ((value - min) / span).clamp(0.0, 1.0) as f32;
        content.bottom() - normalized * content.height()
    };

    match module.variant.unwrap_or_default() {
        GraphVariant::Line => {
            let color = runtime
                .history
                .back()
                .map(|value| theme.level_color(*value, module.warnlevel, module.critlevel))
                .unwrap_or(theme.accent);

            if values.len() == 1 {
                painter.circle_filled(pos2(content.center().x, y_for(values[0])), 2.5, color);
            } else {
                let points = values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let x = content.left()
                            + index as f32 / (values.len() - 1) as f32 * content.width();
                        pos2(x, y_for(*value))
                    })
                    .collect();
                painter.add(Shape::line(points, Stroke::new(2.0, color)));
            }
        }
        GraphVariant::Bar => {
            let slot = content.width() / values.len() as f32;
            let gap = (slot * 0.18).clamp(0.5, 4.0);

            for (index, value) in values.iter().enumerate() {
                let left = content.left() + index as f32 * slot + gap;
                let right = content.left() + (index + 1) as f32 * slot - gap;
                if right <= left {
                    continue;
                }
                let top = y_for(*value);
                let bar = Rect::from_min_max(pos2(left, top), pos2(right, content.bottom()));
                let color = theme.level_color(*value, module.warnlevel, module.critlevel);
                painter.rect_filled(bar, CornerRadius::same(1), color);
            }
        }
    }

    painter.line_segment(
        [content.left_bottom(), content.right_bottom()],
        Stroke::new(1.0, theme.border),
    );

    if let Some(outcome) = &runtime.outcome {
        if let Some(message) = outcome.error_message() {
            let short = message.lines().next().unwrap_or("error");
            painter.text(
                content.right_top(),
                Align2::RIGHT_TOP,
                short,
                FontId::proportional(11.0),
                theme.crit,
            );
        } else {
            let text = format_value(&outcome.value, module);
            painter.text(
                content.right_top(),
                Align2::RIGHT_TOP,
                text,
                FontId::proportional(12.0),
                theme.muted,
            );
        }
    }
}

fn draw_value(
    painter: &Painter,
    content: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };
    if let Some(message) = outcome.error_message() {
        draw_error(painter, content, &message, theme);
        return;
    }

    if matches!(&outcome.value, Value::Text(text) if text.trim().is_empty()) {
        if let Some(message) = outcome.failure_message() {
            draw_error(painter, content, &message, theme);
            return;
        }
    }

    let text = format_value(&outcome.value, module);
    let color = outcome
        .value
        .as_number()
        .map(|value| theme.level_color(value, module.warnlevel, module.critlevel))
        .unwrap_or(theme.text);

    draw_fit_text(painter, content, &text, color, 52.0, 9.0, false);
}

fn draw_raw(painter: &Painter, content: Rect, theme: &Theme, runtime: &Runtime) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };

    let text = outcome.raw_or_stderr();
    if text.is_empty() {
        draw_error(
            painter,
            content,
            &outcome
                .error_message()
                .unwrap_or_else(|| "no output".to_string()),
            theme,
        );
        return;
    }

    draw_text_block(painter, content, &text, theme.text, false);
}

fn draw_log(painter: &Painter, content: Rect, theme: &Theme, runtime: &Runtime) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };

    let text = outcome.raw_or_stderr();
    if text.is_empty() {
        draw_error(
            painter,
            content,
            &outcome
                .error_message()
                .unwrap_or_else(|| "no output".to_string()),
            theme,
        );
        return;
    }

    draw_text_block(painter, content, &text, theme.text, true);
}

fn draw_bool(painter: &Painter, content: Rect, theme: &Theme, runtime: &Runtime) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };
    if let Some(message) = outcome.error_message() {
        draw_error(painter, content, &message, theme);
        return;
    }
    let Some(value) = outcome.value.as_bool() else {
        let message = outcome
            .failure_message()
            .unwrap_or_else(|| "expected a boolean".to_string());
        draw_error(painter, content, &message, theme);
        return;
    };

    let radius = (content.width().min(content.height()) * 0.28).clamp(4.0, 64.0);
    let center = content.center();
    painter.circle_filled(center, radius, if value { theme.ok } else { theme.crit });
    painter.circle_stroke(center, radius, Stroke::new(2.0, theme.border));
}

fn draw_switch(
    painter: &Painter,
    content: Rect,
    module: &ModuleConfig,
    theme: &Theme,
    runtime: &Runtime,
) {
    let Some(outcome) = &runtime.outcome else {
        draw_waiting(painter, content, theme);
        return;
    };

    let key = outcome.switch_key();
    let state = module
        .states
        .iter()
        .find(|state| state.matches(&key, outcome.exit));

    let Some(state) = state else {
        if key.is_empty() {
            if let Some(message) = outcome.failure_message() {
                draw_error(painter, content, &message, theme);
            } else {
                draw_waiting(painter, content, theme);
            }
        } else if let Some(message) = outcome.error_message() {
            draw_error(painter, content, &message, theme);
        } else {
            draw_fit_text(painter, content, &key, theme.muted, 22.0, 9.0, false);
        }
        return;
    };

    let color = theme.resolve(&state.color);
    painter.rect_filled(content, CornerRadius::same(6), color);

    let text = state.text.clone().unwrap_or_else(|| key.clone());
    draw_fit_text(
        painter,
        content,
        &text,
        theme.contrast_text(color),
        26.0,
        9.0,
        false,
    );
}

fn explicit_bounds(module: &ModuleConfig) -> Option<(f64, f64)> {
    let min = module.min.unwrap_or(0.0);
    let max = module.max?;
    (max > min).then_some((min, max))
}

fn meter_bounds(module: &ModuleConfig, runtime: &Runtime, value: f64) -> (f64, f64) {
    if let Some(bounds) = explicit_bounds(module) {
        return bounds;
    }

    let min = module.min.unwrap_or(0.0);
    if module.is_percent() {
        return (min, 100.0_f64.max(min + 1.0));
    }

    let observed = runtime.seen_max.max(value);
    let max = if observed.is_finite() {
        (observed * 1.25).max(min + 1.0)
    } else {
        min + 1.0
    };
    (min, max)
}

fn graph_bounds(module: &ModuleConfig, runtime: &Runtime, values: &[f64]) -> (f64, f64) {
    if let Some(bounds) = explicit_bounds(module) {
        return bounds;
    }

    if module.is_percent() {
        return (0.0, 100.0);
    }

    let mut min = runtime
        .seen_min
        .min(values.iter().copied().fold(f64::INFINITY, f64::min));
    let mut max = runtime
        .seen_max
        .max(values.iter().copied().fold(f64::NEG_INFINITY, f64::max));

    if !min.is_finite() || !max.is_finite() {
        return (0.0, 1.0);
    }

    if (max - min).abs() < f64::EPSILON {
        min -= 1.0;
        max += 1.0;
    } else {
        let padding = (max - min) * 0.05;
        min -= padding;
        max += padding;
    }

    (min, max)
}

fn format_value(value: &Value, module: &ModuleConfig) -> String {
    match value {
        Value::Float(value) => format_number(*value, module.displaytype.as_deref()),
        Value::Int(value) => format_integer(*value, module.displaytype.as_deref()),
        Value::Bool(value) => value.to_string(),
        Value::Text(text) => text.clone(),
        Value::Error(message) => message.clone(),
    }
}

fn format_number(value: f64, displaytype: Option<&str>) -> String {
    let Some(unit) = displaytype.map(str::trim).filter(|unit| !unit.is_empty()) else {
        return trim_float(value, 1);
    };

    if unit.eq_ignore_ascii_case("percent") || unit == "%" {
        format!("{}%", trim_float(value, 1))
    } else if unit.eq_ignore_ascii_case("raw") {
        trim_float(value, 3)
    } else {
        format!("{} {unit}", trim_float(value, 1))
    }
}

fn format_integer(value: i64, displaytype: Option<&str>) -> String {
    match displaytype.map(str::trim).filter(|unit| !unit.is_empty()) {
        None => value.to_string(),
        Some(unit) if unit.eq_ignore_ascii_case("percent") || unit == "%" => {
            format!("{value}%")
        }
        Some(unit) if unit.eq_ignore_ascii_case("raw") => value.to_string(),
        Some(unit) => format!("{value} {unit}"),
    }
}

fn trim_float(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return value.to_string();
    }

    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if text == "-0" {
        text = "0".to_string();
    }
    text
}

fn draw_fit_text(
    painter: &Painter,
    area: Rect,
    text: &str,
    color: Color32,
    max_size: f32,
    min_size: f32,
    monospace: bool,
) {
    let size = fit_size(text, area.size(), max_size, min_size, monospace);
    let font = if monospace {
        FontId::monospace(size)
    } else {
        FontId::proportional(size)
    };
    painter
        .with_clip_rect(area)
        .text(area.center(), Align2::CENTER_CENTER, text, font, color);
}

fn fit_size(text: &str, available: Vec2, max_size: f32, min_size: f32, monospace: bool) -> f32 {
    let width_factor = if monospace { 0.62 } else { 0.55 };
    let mut size = max_size;

    while size > min_size {
        let width = text.chars().count() as f32 * size * width_factor;
        if width <= available.x && size * 1.25 <= available.y {
            break;
        }
        size -= 1.0;
    }

    size.max(min_size)
}

fn draw_text_block(painter: &Painter, content: Rect, text: &str, color: Color32, tail: bool) {
    let font = FontId::monospace(12.0);
    let line_height = 14.0;
    let max_lines = (content.height() / line_height).floor().max(1.0) as usize;
    let lines: Vec<&str> = text.lines().collect();
    let start = if tail {
        lines.len().saturating_sub(max_lines)
    } else {
        0
    };
    let end = (start + max_lines).min(lines.len());

    let painter = painter.with_clip_rect(content);
    for (offset, line) in lines[start..end].iter().enumerate() {
        painter.text(
            pos2(content.left(), content.top() + offset as f32 * line_height),
            Align2::LEFT_TOP,
            *line,
            font.clone(),
            color,
        );
    }
}

fn draw_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    thickness: f32,
    start: f32,
    sweep: f32,
    color: Color32,
) {
    if sweep.abs() < 0.001 || radius <= 0.0 {
        return;
    }

    let steps = (((sweep.abs() * radius) / thickness.max(1.0)).ceil() as usize).clamp(2, 240);
    let inner = (radius - thickness * 0.5).max(0.0);
    let outer = radius + thickness * 0.5;
    let step = sweep / steps as f32;

    for index in 0..steps {
        let a0 = start + step * index as f32;
        let a1 = a0 + step;
        let points = vec![
            center + vec2(a0.cos() * inner, a0.sin() * inner),
            center + vec2(a0.cos() * outer, a0.sin() * outer),
            center + vec2(a1.cos() * outer, a1.sin() * outer),
            center + vec2(a1.cos() * inner, a1.sin() * inner),
        ];
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    }
}

fn draw_waiting(painter: &Painter, content: Rect, theme: &Theme) {
    painter.with_clip_rect(content).text(
        content.center(),
        Align2::CENTER_CENTER,
        "waiting…",
        FontId::proportional(13.0),
        theme.muted,
    );
}

fn draw_error(painter: &Painter, content: Rect, message: &str, theme: &Theme) {
    draw_fit_text(painter, content, message, theme.crit, 16.0, 9.0, false);
}

fn dim(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_units() {
        assert_eq!(format_number(12.34, Some("percent")), "12.3%");
        assert_eq!(format_number(12.0, Some("GB")), "12 GB");
        assert_eq!(format_integer(3, Some("%")), "3%");
        assert_eq!(trim_float(5.0, 2), "5");
    }

    #[test]
    fn meter_auto_scales() {
        let mut module = crate::config::ModuleConfig {
            kind: ModuleKind::Meter,
            title: None,
            command: String::new(),
            returntype: crate::config::ReturnType::Float,
            displaytype: None,
            gridpos: "0,0".into(),
            gridsize: "1,1".into(),
            warnlevel: None,
            critlevel: None,
            direction: None,
            min: Some(0.0),
            max: Some(0.0),
            variant: None,
            history: None,
            states: Vec::new(),
            onclick: None,
        };
        let runtime = Runtime {
            seen_max: 8.0,
            ..Runtime::default()
        };
        assert_eq!(meter_bounds(&module, &runtime, 8.0), (0.0, 10.0));

        module.displaytype = Some("percent".into());
        assert_eq!(meter_bounds(&module, &runtime, 8.0), (0.0, 100.0));
    }
}
