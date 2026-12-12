use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use eframe::egui::{self, CornerRadius, FontId, Key};

use crate::command::Outcome;
use crate::config::Config;
use crate::layout::Grid;
use crate::modules::{self, Runtime};
use crate::runner::Runner;
use crate::theme::Theme;

pub struct ViewerApp {
    config: Config,
    theme: Theme,
    runtime: Vec<Runtime>,
    receiver: Receiver<Vec<Outcome>>,
    _runner: Runner,
}

impl ViewerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, config: Config, theme: Theme) -> Self {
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
            _runner: runner,
        }
    }
}

impl eframe::App for ViewerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_millis(100));

        while let Ok(batch) = self.receiver.try_recv() {
            for (index, outcome) in batch.into_iter().enumerate() {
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

        if self.config.modules.is_empty() {
            painter.text(
                bounds.center(),
                egui::Align2::CENTER_CENTER,
                "No modules configured",
                FontId::proportional(20.0),
                self.theme.muted,
            );
            return;
        }

        let grid = Grid::new(&self.config);

        for (index, module) in self.config.modules.iter().enumerate() {
            let cell = grid.cell(bounds, module);
            if cell.width() < 4.0 || cell.height() < 4.0 {
                continue;
            }
            if let Some(runtime) = self.runtime.get(index) {
                modules::draw(painter, cell, module, &self.theme, runtime);
            }
        }
    }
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
