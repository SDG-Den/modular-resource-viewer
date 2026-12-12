use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontId, Key, Rect, Stroke,
    StrokeKind,
};

use crate::command::Outcome;
use crate::config::{Config, OnClick, OnClickMode};
use crate::layout::Grid;
use crate::modules::{self, Runtime};
use crate::runner::Runner;
use crate::theme::Theme;

pub struct ViewerApp {
    config: Config,
    theme: Theme,
    runtime: Vec<Runtime>,
    receiver: Receiver<Vec<(usize, Outcome)>>,
    notice: Option<&'static str>,
    runner: Runner,
}

impl ViewerApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        theme: Theme,
        notice: Option<&'static str>,
    ) -> Self {
        apply_style(&cc.egui_ctx, &theme);

        let (sender, receiver) = mpsc::channel();
        let runner = Runner::spawn(config.clone(), sender);
        let runtime = (0..config.modules.len())
            .map(|_| Runtime::default())
            .collect();

        Self {
            config,
            theme,
            runtime,
            receiver,
            notice,
            runner,
        }
    }
}

impl eframe::App for ViewerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_millis(100));

        while let Ok(batch) = self.receiver.try_recv() {
            for (index, outcome) in batch {
                if let (Some(runtime), Some(module)) =
                    (self.runtime.get_mut(index), self.config.modules.get(index))
                {
                    runtime.apply(outcome, module);
                }
            }
        }

        if ui.input(|input| input.key_pressed(Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let bounds = ui.max_rect();
        let painter = ui.painter();
        painter.rect_filled(bounds, CornerRadius::ZERO, self.theme.background);

        if let Some(notice) = self.notice {
            draw_centered_text(painter, bounds, notice, &self.theme);
            return;
        }

        if self.config.modules.is_empty() {
            painter.text(
                bounds.center(),
                Align2::CENTER_CENTER,
                "No modules configured",
                FontId::proportional(20.0),
                self.theme.muted,
            );
            return;
        }

        let grid = Grid::new(&self.config);
        let mut cells = Vec::with_capacity(self.config.modules.len());

        for (index, module) in self.config.modules.iter().enumerate() {
            let cell = grid.cell(bounds, module);
            if cell.width() < 4.0 || cell.height() < 4.0 {
                continue;
            }
            if let Some(runtime) = self.runtime.get(index) {
                modules::draw(painter, cell, module, &self.theme, runtime);
                cells.push((index, cell));
            }
        }

        let (clicked, click_pos, hover_pos) = ui.input(|input| {
            (
                input.pointer.button_clicked(egui::PointerButton::Primary),
                input.pointer.interact_pos(),
                input.pointer.hover_pos(),
            )
        });

        for (index, cell) in &cells {
            let module = &self.config.modules[*index];
            let button_rect = run_button_rect(*cell);
            let hovering_button = button_rect
                .zip(hover_pos)
                .is_some_and(|(rect, pos)| rect.contains(pos));
            let hovered = hover_pos.is_some_and(|pos| cell.contains(pos));
            let has_action = module.onclick.as_ref().is_some_and(OnClick::is_enabled);

            if hovering_button || (has_action && hovered) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            if has_action && hovered && !hovering_button {
                painter.rect_stroke(
                    *cell,
                    CornerRadius::same(8),
                    Stroke::new(1.5, self.theme.accent),
                    StrokeKind::Inside,
                );
            }

            if let Some(rect) = button_rect {
                draw_run_button(painter, rect, hovering_button, &self.theme);
            }
        }

        if clicked {
            if let Some(pos) = click_pos {
                if let Some((index, cell)) = cells.iter().rev().find(|(_, cell)| cell.contains(pos))
                {
                    let module = &self.config.modules[*index];
                    let clicked_button =
                        run_button_rect(*cell).is_some_and(|rect| rect.contains(pos));

                    if clicked_button {
                        self.runner.request_run(*index);
                    } else if let Some(onclick) = &module.onclick {
                        match onclick {
                            OnClick::Mode(OnClickMode::Run) => self.runner.request_run(*index),
                            OnClick::Mode(OnClickMode::None) => {}
                            OnClick::Exec(exec) => self.runner.request_exec(exec.command.clone()),
                        }
                    }
                }
            }
        }
    }
}

fn run_button_rect(cell: Rect) -> Option<Rect> {
    if cell.width() < 54.0 || cell.height() < 44.0 {
        return None;
    }

    Some(Rect::from_center_size(
        pos2(cell.right() - 18.0, cell.top() + 18.0),
        vec2(28.0, 18.0),
    ))
}

fn draw_run_button(painter: &egui::Painter, rect: Rect, hovered: bool, theme: &Theme) {
    let (fill, text) = if hovered {
        (theme.accent, theme.contrast_text(theme.accent))
    } else {
        (Color32::TRANSPARENT, theme.muted)
    };

    painter.rect_filled(rect, CornerRadius::same(5), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0, theme.border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "RUN",
        FontId::proportional(9.0),
        text,
    );
}

fn draw_centered_text(painter: &egui::Painter, bounds: Rect, text: &str, theme: &Theme) {
    let wrap_width = (bounds.width() * 0.8).clamp(160.0, 900.0);
    let galley = painter.layout(
        text.to_owned(),
        FontId::proportional(24.0),
        theme.text,
        wrap_width,
    );
    let position = bounds.center() - galley.size() * 0.5;
    painter.galley(position, galley, theme.text);
}

fn apply_style(ctx: &egui::Context, theme: &Theme) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = egui::Visuals::dark();
        style.visuals.override_text_color = Some(theme.text);
        style.visuals.panel_fill = theme.background;
        style.visuals.window_fill = theme.background;
        style.visuals.faint_bg_color = theme.surface;
    });
}
