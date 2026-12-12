use eframe::egui::{pos2, Rect};

use crate::config::{Config, ModuleConfig};

pub struct Grid {
    columns: u32,
    rows: u32,
    gap: f32,
}

impl Grid {
    pub fn new(config: &Config) -> Self {
        Self {
            columns: config.gridwidth.max(1),
            rows: config.gridheight.max(1),
            gap: config.gap as f32,
        }
    }

    /// Cell rectangle for a module, with half a gap of padding on every side.
    pub fn cell(&self, bounds: Rect, module: &ModuleConfig) -> Rect {
        let cell = module.grid_rect(self.columns, self.rows);
        let cell_width = bounds.width() / self.columns as f32;
        let cell_height = bounds.height() / self.rows as f32;

        let min = pos2(
            bounds.left() + cell.x as f32 * cell_width,
            bounds.top() + cell.y as f32 * cell_height,
        );
        let max = pos2(
            bounds.left() + (cell.x + cell.w) as f32 * cell_width,
            bounds.top() + (cell.y + cell.h) as f32 * cell_height,
        );

        Rect::from_min_max(min, max).shrink(self.gap * 0.5)
    }
}
