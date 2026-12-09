//! Scientific graphics and interactive figure canvas.

use crate::execution::{GraphicsState, PlotItem};
use crate::theme::Theme;
use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use rustlab_plot::{Axes, Figure, Scale, Series};
use std::sync::Arc;

pub struct FiguresPanel {
    pub selected_figure_id: usize,
    pub view_offset: Vec2,
    pub view_zoom: f32,
}

impl Default for FiguresPanel {
    fn default() -> Self {
        Self {
            selected_figure_id: 1,
            view_offset: Vec2::ZERO,
            view_zoom: 1.0,
        }
    }
}

impl FiguresPanel {
    /// Paint the figures panel.
    ///
    /// When the unified engine has produced figures, they are authoritative.
    /// The legacy `GraphicsState` painter remains only as a fallback for
    /// sessions whose plot builtins have not yet been routed through
    /// `rustlab_plot`.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        graphics: &mut GraphicsState,
        figures: &[Arc<Figure>],
        on_close_figure: &mut Option<usize>,
        on_new_figure: &mut bool,
    ) {
        if figures.is_empty() {
            self.show_legacy(ui, theme, graphics, on_close_figure);
        } else {
            self.show_unified(ui, theme, figures, on_close_figure, on_new_figure);
        }
    }

    fn show_legacy(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        graphics: &mut GraphicsState,
        on_close_figure: &mut Option<usize>,
    ) {
        ui.vertical(|ui| {
            // Figure tabs and actions. Wrapping is required because the right
            // dock can be as narrow as one third of a scaled display.
            ui.horizontal_wrapped(|ui| {
                ui.heading("Figures");
                ui.separator();

                if graphics.figures.is_empty() {
                    // Provide a default empty figure
                    graphics.get_or_create_figure(1);
                }

                for fig in &graphics.figures {
                    let is_selected = self.selected_figure_id == fig.id;
                    let tab_title = fig.title.clone();

                    let btn = ui.selectable_label(is_selected, tab_title);
                    if btn.clicked() {
                        self.selected_figure_id = fig.id;
                        graphics.current_figure = Some(fig.id);
                    }
                    let close = ui.small_button("X").on_hover_text("Close Figure");
                    crate::actions::AppAction::CloseFigure.register_control(
                        ui.ctx(),
                        close.id,
                        close.rect,
                    );
                    if close.clicked() {
                        *on_close_figure = Some(fig.id);
                    }
                }

                let new_btn = ui
                    .button("+ New")
                    .on_hover_text("Create new figure (figure)");
                let _ =
                    crate::ui_registry::register(ui.ctx(), "figures.new", new_btn.id, new_btn.rect);
                if new_btn.clicked() {
                    let next_id = graphics.figures.iter().map(|f| f.id).max().unwrap_or(0) + 1;
                    graphics.get_or_create_figure(next_id);
                    self.selected_figure_id = next_id;
                }
                let reset = ui.button("Reset View");
                let _ =
                    crate::ui_registry::register(ui.ctx(), "figures.reset", reset.id, reset.rect);
                if reset.clicked() {
                    self.view_offset = Vec2::ZERO;
                    self.view_zoom = 1.0;
                }
            });

            ui.separator();

            let fig = match graphics
                .figures
                .iter_mut()
                .find(|f| f.id == self.selected_figure_id)
            {
                Some(f) => f,
                None => {
                    if let Some(first) = graphics.figures.first_mut() {
                        self.selected_figure_id = first.id;
                        first
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label("No active figures");
                        });
                        return;
                    }
                }
            };

            // Plot controls bar
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&fig.title).strong().color(theme.accent));
                ui.separator();
                let ax = fig.current_axes_mut();
                ui.checkbox(&mut ax.grid, "Grid");
                ui.separator();
                ui.label(format!("Series: {}", fig.total_series()));
            });

            ui.add_space(4.0);

            // Render interactive plot canvas
            let (canvas_rect, response) =
                ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());

            // Pan and zoom interaction
            if response.dragged() {
                self.view_offset += response.drag_delta();
            }

            let painter = ui.painter_at(canvas_rect);

            // Background fill
            painter.rect_filled(canvas_rect, 0.0, theme.editor_bg);
            painter.rect_stroke(
                canvas_rect,
                0.0,
                Stroke::new(1.0_f32, theme.border),
                StrokeKind::Inside,
            );

            let _ = fig.current_axes_mut(); // Ensure at least one axes exists

            if fig.axes.iter().all(|a| a.items.is_empty()) {
                let hint = "This panel shows plots from your workspace.";
                let galley = painter.layout(
                    hint.to_string(),
                    egui::FontId::proportional(14.0),
                    theme.text_secondary,
                    (canvas_rect.width() - 40.0).max(80.0),
                );
                let hint_rect =
                    egui::Align2::CENTER_CENTER.anchor_size(canvas_rect.center(), galley.size());
                painter.galley(hint_rect.min, galley, theme.text_secondary);
                return;
            }

            let is_multi = fig.axes.len() > 1
                || fig
                    .axes
                    .iter()
                    .any(|a| a.position.0 > 1 || a.position.1 > 1);

            for ax in &fig.axes {
                // Determine plot area
                let plot_box = if !is_multi {
                    Rect::from_min_max(
                        Pos2::new(canvas_rect.min.x + 50.0, canvas_rect.min.y + 20.0),
                        Pos2::new(canvas_rect.max.x - 20.0, canvas_rect.max.y - 40.0),
                    )
                } else {
                    let (m, n, p) = ax.position;
                    let m = m.max(1);
                    let n = n.max(1);
                    let gap = 40.0_f32;
                    let total_w = (canvas_rect.width() - 70.0 - (n as f32 - 1.0) * gap).max(10.0);
                    let total_h = (canvas_rect.height() - 60.0 - (m as f32 - 1.0) * gap).max(10.0);
                    let cell_w = total_w / (n as f32);
                    let cell_h = total_h / (m as f32);
                    let zero_idx = p.saturating_sub(1);
                    let r = (zero_idx / n) as f32;
                    let c = (zero_idx % n) as f32;
                    let x0 = canvas_rect.min.x + 50.0 + c * (cell_w + gap);
                    let y0 = canvas_rect.min.y + 20.0 + r * (cell_h + gap);
                    Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x0 + cell_w, y0 + cell_h))
                };

                let is_hovered = ui.rect_contains_pointer(plot_box);
                let border_stroke = if is_hovered {
                    Stroke::new(2.0_f32, theme.accent)
                } else {
                    Stroke::new(1.5_f32, theme.border)
                };

                // Draw Axes border
                painter.rect_stroke(plot_box, 0.0, border_stroke, StrokeKind::Inside);

                if ax.items.is_empty() {
                    continue;
                }

                // Determine data bounds
                let mut min_x = f64::INFINITY;
                let mut max_x = f64::NEG_INFINITY;
                let mut min_y = f64::INFINITY;
                let mut max_y = f64::NEG_INFINITY;

                for item in &ax.items {
                    match item {
                        PlotItem::Line { x, y, .. }
                        | PlotItem::Scatter { x, y, .. }
                        | PlotItem::Bar { x, y, .. } => {
                            for (&vx, &vy) in x.iter().zip(y.iter()) {
                                if vx.is_finite() && vy.is_finite() {
                                    min_x = min_x.min(vx);
                                    max_x = max_x.max(vx);
                                    min_y = min_y.min(vy);
                                    max_y = max_y.max(vy);
                                }
                            }
                        }
                        PlotItem::Histogram { values, .. } => {
                            for &v in values {
                                if v.is_finite() {
                                    min_x = min_x.min(v);
                                    max_x = max_x.max(v);
                                }
                            }
                            min_y = 0.0;
                            max_y = max_y.max(10.0);
                        }
                    }
                }

                if !min_x.is_finite() || !max_x.is_finite() || min_x == max_x {
                    min_x = 0.0;
                    max_x = 10.0;
                }
                if !min_y.is_finite() || !max_y.is_finite() || min_y == max_y {
                    min_y = 0.0;
                    max_y = 10.0;
                }

                // Coordinate mapping: data (x, y) -> screen (px, py)
                let to_screen = |dx: f64, dy: f64| -> Pos2 {
                    let norm_x = (dx - min_x) / (max_x - min_x);
                    let norm_y = (dy - min_y) / (max_y - min_y);
                    Pos2::new(
                        plot_box.min.x + (norm_x as f32) * plot_box.width() + self.view_offset.x,
                        plot_box.max.y - (norm_y as f32) * plot_box.height() + self.view_offset.y,
                    )
                };

                // Draw grid lines
                if ax.grid {
                    let grid_stroke =
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(80, 80, 80, 70));
                    for i in 0..=5 {
                        let frac = i as f32 / 5.0;
                        let gx = plot_box.min.x + frac * plot_box.width();
                        let gy = plot_box.min.y + frac * plot_box.height();
                        painter.line_segment(
                            [Pos2::new(gx, plot_box.min.y), Pos2::new(gx, plot_box.max.y)],
                            grid_stroke,
                        );
                        painter.line_segment(
                            [Pos2::new(plot_box.min.x, gy), Pos2::new(plot_box.max.x, gy)],
                            grid_stroke,
                        );
                    }
                }

                // Axis labels & tick numbers
                for i in 0..=5 {
                    let frac = i as f64 / 5.0;
                    let val_x = min_x + frac * (max_x - min_x);
                    let val_y = min_y + frac * (max_y - min_y);
                    let pt_x = to_screen(val_x, min_y);
                    let pt_y = to_screen(min_x, val_y);

                    painter.text(
                        Pos2::new(pt_x.x, plot_box.max.y + 8.0),
                        egui::Align2::CENTER_TOP,
                        format!("{val_x:.1}"),
                        egui::FontId::monospace(10.0),
                        theme.text_secondary,
                    );
                    painter.text(
                        Pos2::new(plot_box.min.x - 8.0, pt_y.y),
                        egui::Align2::RIGHT_CENTER,
                        format!("{val_y:.1}"),
                        egui::FontId::monospace(10.0),
                        theme.text_secondary,
                    );
                }

                // Axis titles
                painter.text(
                    Pos2::new(plot_box.center().x, plot_box.max.y + 24.0),
                    egui::Align2::CENTER_TOP,
                    &ax.x_label,
                    egui::FontId::proportional(12.0),
                    theme.text_primary,
                );
                painter.text(
                    Pos2::new(plot_box.min.x - 36.0, plot_box.center().y),
                    egui::Align2::CENTER_CENTER,
                    &ax.y_label,
                    egui::FontId::proportional(12.0),
                    theme.text_primary,
                );

                // Draw plot items
                for item in &ax.items {
                    match item {
                        PlotItem::Line {
                            x, y, color, width, ..
                        } => {
                            let stroke = Stroke::new(
                                *width,
                                Color32::from_rgba_unmultiplied(
                                    color[0], color[1], color[2], color[3],
                                ),
                            );
                            let points: Vec<Pos2> = x
                                .iter()
                                .zip(y.iter())
                                .filter(|(&vx, &vy)| vx.is_finite() && vy.is_finite())
                                .map(|(&vx, &vy)| to_screen(vx, vy))
                                .collect();

                            for pair in points.windows(2) {
                                if plot_box.contains(pair[0]) || plot_box.contains(pair[1]) {
                                    painter.line_segment([pair[0], pair[1]], stroke);
                                }
                            }
                        }
                        PlotItem::Scatter {
                            x,
                            y,
                            color,
                            radius,
                            ..
                        } => {
                            let fill = Color32::from_rgba_unmultiplied(
                                color[0], color[1], color[2], color[3],
                            );
                            for (&vx, &vy) in x.iter().zip(y.iter()) {
                                let pt = to_screen(vx, vy);
                                if plot_box.contains(pt) {
                                    painter.circle_filled(pt, *radius, fill);
                                }
                            }
                        }
                        PlotItem::Bar { x, y, color, .. } => {
                            let fill = Color32::from_rgba_unmultiplied(
                                color[0], color[1], color[2], color[3],
                            );
                            let bar_width = (plot_box.width() / (x.len() as f32).max(1.0)) * 0.6;
                            for (&vx, &vy) in x.iter().zip(y.iter()) {
                                let top = to_screen(vx, vy);
                                let bottom = to_screen(vx, 0.0);
                                let bar_rect = Rect::from_min_max(
                                    Pos2::new(top.x - bar_width / 2.0, top.y),
                                    Pos2::new(top.x + bar_width / 2.0, bottom.y),
                                );
                                painter.rect_filled(bar_rect, 0.0, fill);
                            }
                        }
                        PlotItem::Histogram {
                            values,
                            bins,
                            color,
                            ..
                        } => {
                            let fill = Color32::from_rgba_unmultiplied(
                                color[0], color[1], color[2], color[3],
                            );
                            let num_bins = (*bins).max(5);
                            let _bin_width_data = (max_x - min_x) / num_bins as f64;
                            let mut counts = vec![0usize; num_bins];

                            for &v in values {
                                if v >= min_x && v <= max_x {
                                    let b = (((v - min_x) / (max_x - min_x))
                                        * (num_bins as f64 - 1.0))
                                        as usize;
                                    if b < num_bins {
                                        counts[b] += 1;
                                    }
                                }
                            }
                            let max_count = counts.iter().copied().max().unwrap_or(1) as f64;
                            let screen_bin_w = plot_box.width() / num_bins as f32;

                            for (i, &cnt) in counts.iter().enumerate() {
                                let h = (cnt as f64 / max_count) * (plot_box.height() as f64);
                                let rx = plot_box.min.x + i as f32 * screen_bin_w;
                                let ry = plot_box.max.y - h as f32;
                                let r = Rect::from_min_max(
                                    Pos2::new(rx, ry),
                                    Pos2::new(rx + screen_bin_w * 0.9, plot_box.max.y),
                                );
                                painter.rect_filled(r, 0.0, fill);
                            }
                        }
                    }
                }

                if is_hovered {
                    if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                        let norm_x = ((ptr.x - plot_box.min.x) / plot_box.width()).clamp(0.0, 1.0);
                        let norm_y = ((plot_box.max.y - ptr.y) / plot_box.height()).clamp(0.0, 1.0);
                        let data_x = min_x + (norm_x as f64) * (max_x - min_x);
                        let data_y = min_y + (norm_y as f64) * (max_y - min_y);
                        let readout = format!("({:.2}, {:.2})", data_x, data_y);
                        painter.text(
                            Pos2::new(plot_box.max.x - 6.0, plot_box.min.y + 6.0),
                            egui::Align2::RIGHT_TOP,
                            readout,
                            egui::FontId::proportional(11.0),
                            theme.text_secondary,
                        );
                    }
                }
            }
        });
    }

    /// Paint the unified `rustlab_plot::Figure` snapshots.
    fn show_unified(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        figures: &[Arc<Figure>],
        on_close_figure: &mut Option<usize>,
        on_new_figure: &mut bool,
    ) {
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Figures");
                ui.separator();

                for fig in figures {
                    let is_selected = self.selected_figure_id == fig.id;
                    if ui.selectable_label(is_selected, &fig.title).clicked() {
                        self.selected_figure_id = fig.id;
                    }
                    let close = ui.small_button("X").on_hover_text("Close Figure");
                    if close.clicked() {
                        *on_close_figure = Some(fig.id);
                    }
                }

                if ui
                    .button("+ New")
                    .on_hover_text("Create new figure")
                    .clicked()
                {
                    *on_new_figure = true;
                }
                let reset = ui.button("Reset View");
                if reset.clicked() {
                    self.view_offset = Vec2::ZERO;
                    self.view_zoom = 1.0;
                }
            });

            ui.separator();

            let fig = match figures.iter().find(|f| f.id == self.selected_figure_id) {
                Some(f) => f,
                None => {
                    if let Some(first) = figures.first() {
                        self.selected_figure_id = first.id;
                        first
                    } else {
                        return;
                    }
                }
            };

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&fig.title).strong().color(theme.accent));
                ui.separator();
                let total: usize = fig.axes.iter().map(|a| a.series.len()).sum();
                ui.label(format!("Series: {total}"));
                ui.label(format!("Axes: {}", fig.axes.len()));
            });

            ui.add_space(4.0);

            let (canvas_rect, response) =
                ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());

            if response.dragged() {
                self.view_offset += response.drag_delta();
            }
            if response.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.0 {
                    self.view_zoom = (self.view_zoom * (1.0 + scroll * 0.002)).clamp(0.2, 20.0);
                }
            }

            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, theme.editor_bg);
            painter.rect_stroke(
                canvas_rect,
                0.0,
                Stroke::new(1.0_f32, theme.border),
                StrokeKind::Inside,
            );

            if fig.axes.is_empty() {
                let hint = "This figure has no axes yet. Run a plot command.";
                painter.text(
                    canvas_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    hint,
                    egui::FontId::proportional(14.0),
                    theme.text_secondary,
                );
                return;
            }

            let multi = fig.axes.len() > 1 || fig.axes.iter().any(|a| a.subplot_pos.is_some());

            for (index, ax) in fig.axes.iter().enumerate() {
                let plot_box = if !multi {
                    Rect::from_min_max(
                        Pos2::new(canvas_rect.min.x + 56.0, canvas_rect.min.y + 26.0),
                        Pos2::new(canvas_rect.max.x - 24.0, canvas_rect.max.y - 46.0),
                    )
                } else if let Some(pos) = &ax.subplot_pos {
                    let (x0, y0, w, h) = pos.compute_rect(
                        (canvas_rect.min.x + 50.0) as f64,
                        (canvas_rect.min.y + 20.0) as f64,
                        (canvas_rect.width() - 70.0).max(10.0) as f64,
                        (canvas_rect.height() - 60.0).max(10.0) as f64,
                        40.0,
                        40.0,
                    );
                    Rect::from_min_size(
                        Pos2::new(x0 as f32, y0 as f32),
                        Vec2::new(w as f32, h as f32),
                    )
                } else {
                    let count = fig.axes.len();
                    let (x0, y0, w, h) = rustlab_plot::SubplotPosition::single(count, 1, index + 1)
                        .compute_rect(
                            (canvas_rect.min.x + 50.0) as f64,
                            (canvas_rect.min.y + 20.0) as f64,
                            (canvas_rect.width() - 70.0).max(10.0) as f64,
                            (canvas_rect.height() - 60.0).max(10.0) as f64,
                            40.0,
                            40.0,
                        );
                    Rect::from_min_size(
                        Pos2::new(x0 as f32, y0 as f32),
                        Vec2::new(w as f32, h as f32),
                    )
                };

                if plot_box.width() < 8.0 || plot_box.height() < 8.0 {
                    continue;
                }

                let is_hovered = ui.rect_contains_pointer(plot_box);
                let border_stroke = if is_hovered {
                    Stroke::new(2.0_f32, theme.accent)
                } else {
                    Stroke::new(1.0_f32, theme.border)
                };
                painter.rect_stroke(plot_box, 0.0, border_stroke, StrokeKind::Inside);

                let (x_min, x_max, y_min, y_max, z_min, z_max) =
                    rustlab_plot::resolve_limits(ax, &fig.axes);
                let limits4 = (x_min, x_max, y_min, y_max);
                let rect = (
                    plot_box.min.x as f64,
                    plot_box.min.y as f64,
                    plot_box.width() as f64,
                    plot_box.height() as f64,
                );
                let map = PixelMap {
                    rect,
                    limits: limits4,
                    center: plot_box.center(),
                    zoom: self.view_zoom,
                    offset: self.view_offset,
                };

                let x_ticks = axis_ticks(ax, x_min, x_max, true);
                let y_ticks = axis_ticks(ax, y_min, y_max, false);

                if ax.grid {
                    let stroke =
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(128, 128, 128, 60));
                    for t in &x_ticks {
                        let p = map.map_xy(ax, *t, y_min);
                        if p.x >= plot_box.min.x && p.x <= plot_box.max.x {
                            painter.line_segment(
                                [
                                    Pos2::new(p.x, plot_box.min.y),
                                    Pos2::new(p.x, plot_box.max.y),
                                ],
                                stroke,
                            );
                        }
                    }
                    for t in &y_ticks {
                        let p = map.map_xy(ax, x_min, *t);
                        if p.y >= plot_box.min.y && p.y <= plot_box.max.y {
                            painter.line_segment(
                                [
                                    Pos2::new(plot_box.min.x, p.y),
                                    Pos2::new(plot_box.max.x, p.y),
                                ],
                                stroke,
                            );
                        }
                    }
                }

                for t in &x_ticks {
                    let p = map.map_xy(ax, *t, y_min);
                    if p.x < plot_box.min.x - 1.0 || p.x > plot_box.max.x + 1.0 {
                        continue;
                    }
                    painter.text(
                        Pos2::new(p.x, plot_box.max.y + 6.0),
                        egui::Align2::CENTER_TOP,
                        fmt_tick(*t),
                        egui::FontId::monospace(10.0),
                        theme.text_secondary,
                    );
                }
                for t in &y_ticks {
                    let p = map.map_xy(ax, x_min, *t);
                    if p.y < plot_box.min.y - 1.0 || p.y > plot_box.max.y + 1.0 {
                        continue;
                    }
                    painter.text(
                        Pos2::new(plot_box.min.x - 6.0, p.y),
                        egui::Align2::RIGHT_CENTER,
                        fmt_tick(*t),
                        egui::FontId::monospace(10.0),
                        theme.text_secondary,
                    );
                }

                if !ax.title.is_empty() {
                    painter.text(
                        Pos2::new(plot_box.center().x, plot_box.min.y - 6.0),
                        egui::Align2::CENTER_BOTTOM,
                        &ax.title,
                        egui::FontId::proportional(12.0),
                        theme.text_primary,
                    );
                }
                if !ax.xlabel.is_empty() {
                    painter.text(
                        Pos2::new(plot_box.center().x, plot_box.max.y + 22.0),
                        egui::Align2::CENTER_TOP,
                        &ax.xlabel,
                        egui::FontId::proportional(11.0),
                        theme.text_secondary,
                    );
                }
                if !ax.ylabel.is_empty() {
                    painter.text(
                        Pos2::new(plot_box.min.x - 34.0, plot_box.center().y),
                        egui::Align2::CENTER_CENTER,
                        &ax.ylabel,
                        egui::FontId::proportional(11.0),
                        theme.text_secondary,
                    );
                }

                for series in &ax.series {
                    match series {
                        Series::Line(line) => {
                            let stroke = Stroke::new(line.width.max(0.5), color_from(line.color));
                            let mut prev: Option<Pos2> = None;
                            for (&dx, &dy) in line.x.iter().zip(line.y.iter()) {
                                if dx.is_finite() && dy.is_finite() {
                                    let p = map.map_xy(ax, dx, dy);
                                    if let Some(q) = prev {
                                        if segment_visible(plot_box, q, p) {
                                            painter.line_segment([q, p], stroke);
                                        }
                                    }
                                    prev = Some(p);
                                } else {
                                    // NaN is a pen-up break (quiver/stem arrows).
                                    prev = None;
                                }
                            }
                        }
                        Series::Scatter(scatter) => {
                            let fill = color_from(scatter.color);
                            let radius = (scatter.size.max(1.0).sqrt() * 0.5).clamp(1.0, 12.0);
                            for (&dx, &dy) in scatter.x.iter().zip(scatter.y.iter()) {
                                if dx.is_finite() && dy.is_finite() {
                                    let p = map.map_xy(ax, dx, dy);
                                    if plot_box.contains(p) {
                                        painter.circle_filled(p, radius, fill);
                                    }
                                }
                            }
                        }
                        Series::Bar(bar) => {
                            let fill = color_from(bar.color);
                            let width = (plot_box.width() / (bar.x.len().max(1) as f32)) * 0.6;
                            for (&dx, &dy) in bar.x.iter().zip(bar.y.iter()) {
                                if !dx.is_finite() || !dy.is_finite() {
                                    continue;
                                }
                                let top = map.map_xy(ax, dx, dy);
                                let base = map.map_xy(ax, dx, 0.0);
                                let r = Rect::from_min_max(
                                    Pos2::new(top.x - width / 2.0, top.y.min(base.y)),
                                    Pos2::new(top.x + width / 2.0, top.y.max(base.y)),
                                );
                                painter.rect_filled(r, 0.0, fill);
                            }
                        }
                        Series::Histogram(hist) => {
                            draw_histogram(&painter, plot_box, hist, theme);
                        }
                        Series::Surface(surface) => {
                            let limits3 = ([x_min, x_max], [y_min, y_max], [z_min, z_max]);
                            let mut quads =
                                rustlab_plot::project_surface(surface, limits3, &ax.camera, rect);
                            rustlab_plot::sort_quads_back_to_front(&mut quads);
                            for quad in &quads {
                                let t = if (z_max - z_min).abs() < 1e-12 {
                                    0.5
                                } else {
                                    (quad.avg_z - z_min) / (z_max - z_min)
                                };
                                let rgb = rustlab_plot::colormap_lookup(ax.colormap, t);
                                let fill = Color32::from_rgb(
                                    (rgb[0].clamp(0.0, 1.0) * 255.0) as u8,
                                    (rgb[1].clamp(0.0, 1.0) * 255.0) as u8,
                                    (rgb[2].clamp(0.0, 1.0) * 255.0) as u8,
                                );
                                let points: Vec<Pos2> = quad
                                    .points
                                    .iter()
                                    .map(|p| map.place(Pos2::new(p.x as f32, p.y as f32)))
                                    .collect();
                                painter.add(egui::Shape::convex_polygon(
                                    points,
                                    fill,
                                    Stroke::new(0.5_f32, Color32::from_black_alpha(40)),
                                ));
                            }
                        }
                        Series::Line3D(line) => {
                            let stroke = Stroke::new(line.width.max(0.5), color_from(line.color));
                            let limits3 = ([x_min, x_max], [y_min, y_max], [z_min, z_max]);
                            let points =
                                rustlab_plot::project_line3d(line, limits3, &ax.camera, rect);
                            let mapped: Vec<Pos2> = points
                                .iter()
                                .map(|p| map.place(Pos2::new(p.x as f32, p.y as f32)))
                                .collect();
                            for pair in mapped.windows(2) {
                                if segment_visible(plot_box, pair[0], pair[1]) {
                                    painter.line_segment([pair[0], pair[1]], stroke);
                                }
                            }
                        }
                    }
                }

                if ax.legend.is_some() {
                    draw_legend(&painter, plot_box, ax, theme);
                }

                if is_hovered {
                    if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                        let raw = unmap(ptr, map.center, self.view_zoom, self.view_offset);
                        let (dx, dy) = ax.pixel_to_data(raw.x as f64, raw.y as f64, rect, limits4);
                        let readout = format!("({}, {})", fmt_tick(dx), fmt_tick(dy));
                        painter.text(
                            Pos2::new(plot_box.max.x - 6.0, plot_box.min.y + 6.0),
                            egui::Align2::RIGHT_TOP,
                            readout,
                            egui::FontId::proportional(11.0),
                            theme.text_secondary,
                        );
                    }
                }
            }
        });
    }
}

/// Screen-space transform for one axes: data -> pixels, then zoom/pan.
struct PixelMap {
    rect: (f64, f64, f64, f64),
    limits: (f64, f64, f64, f64),
    center: Pos2,
    zoom: f32,
    offset: Vec2,
}

impl PixelMap {
    fn map_xy(&self, ax: &Axes, dx: f64, dy: f64) -> Pos2 {
        let (px, py) = ax.data_to_pixel(dx, dy, self.rect, self.limits);
        self.place(Pos2::new(px as f32, py as f32))
    }

    fn place(&self, p: Pos2) -> Pos2 {
        Pos2::new(
            self.center.x + (p.x - self.center.x) * self.zoom + self.offset.x,
            self.center.y + (p.y - self.center.y) * self.zoom + self.offset.y,
        )
    }
}

/// Invert the zoom/pan transform so pointer readouts stay in data space.
fn unmap(p: Pos2, center: Pos2, zoom: f32, offset: Vec2) -> Pos2 {
    let zoom = if zoom.abs() < 1e-6 { 1.0 } else { zoom };
    Pos2::new(
        center.x + (p.x - center.x - offset.x) / zoom,
        center.y + (p.y - center.y - offset.y) / zoom,
    )
}

fn color_from(c: [f32; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (c[0].clamp(0.0, 1.0) * 255.0) as u8,
        (c[1].clamp(0.0, 1.0) * 255.0) as u8,
        (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        (c[3].clamp(0.0, 1.0) * 255.0) as u8,
    )
}

fn segment_visible(plot_box: Rect, a: Pos2, b: Pos2) -> bool {
    let seg = Rect::from_two_pos(a, b);
    seg.intersects(plot_box.expand(2.0))
}

fn axis_ticks(ax: &Axes, lo: f64, hi: f64, x_axis: bool) -> Vec<f64> {
    let scale = if x_axis { ax.xscale } else { ax.yscale };
    if matches!(scale, Scale::Log) {
        let lo = if lo <= 0.0 { 1e-10 } else { lo };
        let hi = if hi <= lo { lo * 10.0 } else { hi };
        let mut ticks = Vec::new();
        for exp in (lo.log10().floor() as i32)..=(hi.log10().ceil() as i32) {
            let value = 10f64.powi(exp);
            if value >= lo * 0.999 && value <= hi * 1.001 {
                ticks.push(value);
            }
        }
        if ticks.is_empty() {
            ticks.push(lo);
            ticks.push(hi);
        }
        ticks
    } else {
        rustlab_plot::nice_ticks(lo, hi, 6)
    }
}

fn fmt_tick(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let magnitude = value.abs();
    if !magnitude.is_finite() {
        return "-".to_string();
    }
    if magnitude >= 1e4 || magnitude < 1e-3 {
        return format!("{value:.1e}");
    }
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn draw_histogram(
    painter: &egui::Painter,
    plot_box: Rect,
    hist: &rustlab_plot::Histogram,
    theme: &Theme,
) {
    let bins = hist.bins.max(5);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in &hist.values {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    if !lo.is_finite() || !hi.is_finite() || (hi - lo).abs() < 1e-12 {
        lo = 0.0;
        hi = 1.0;
    }
    let mut counts = vec![0usize; bins];
    for &v in &hist.values {
        if v.is_finite() {
            let t = (v - lo) / (hi - lo);
            let idx = ((t * bins as f64) as usize).min(bins - 1);
            counts[idx] += 1;
        }
    }
    let max_count = counts.iter().copied().max().unwrap_or(1).max(1) as f32;
    let bin_w = plot_box.width() / bins as f32;
    let fill = color_from(hist.color);
    for (i, &count) in counts.iter().enumerate() {
        let h = (count as f32 / max_count) * plot_box.height();
        let x = plot_box.min.x + i as f32 * bin_w;
        let r = Rect::from_min_max(
            Pos2::new(x, plot_box.max.y - h),
            Pos2::new(x + bin_w * 0.9, plot_box.max.y),
        );
        painter.rect_filled(r, 0.0, fill);
    }
    painter.text(
        Pos2::new(plot_box.min.x + 4.0, plot_box.min.y + 4.0),
        egui::Align2::LEFT_TOP,
        format!("{} values", hist.values.len()),
        egui::FontId::proportional(10.0),
        theme.text_secondary,
    );
}

fn series_label(series: &Series, index: usize) -> String {
    let name = match series {
        Series::Line(s) => &s.name,
        Series::Scatter(s) => &s.name,
        Series::Bar(s) => &s.name,
        Series::Histogram(s) => &s.name,
        Series::Surface(s) => &s.name,
        Series::Line3D(s) => &s.name,
    };
    if name.is_empty() {
        format!("Series {}", index + 1)
    } else {
        name.clone()
    }
}

fn series_color(series: &Series) -> [f32; 4] {
    match series {
        Series::Line(s) => s.color,
        Series::Scatter(s) => s.color,
        Series::Bar(s) => s.color,
        Series::Histogram(s) => s.color,
        Series::Surface(s) => s.color,
        Series::Line3D(s) => s.color,
    }
}

fn draw_legend(painter: &egui::Painter, plot_box: Rect, ax: &Axes, theme: &Theme) {
    if ax.series.is_empty() {
        return;
    }
    let row_h = 14.0;
    let width = 132.0_f32;
    let height = row_h * ax.series.len() as f32 + 8.0;
    let rect = Rect::from_min_size(
        Pos2::new(plot_box.max.x - width - 6.0, plot_box.min.y + 6.0),
        Vec2::new(width, height),
    );
    painter.rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(24, 24, 24, 210));
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, theme.border),
        StrokeKind::Inside,
    );
    for (i, series) in ax.series.iter().enumerate() {
        let y = rect.min.y + 4.0 + row_h * i as f32 + row_h * 0.5;
        painter.line_segment(
            [
                Pos2::new(rect.min.x + 6.0, y),
                Pos2::new(rect.min.x + 24.0, y),
            ],
            Stroke::new(2.0_f32, color_from(series_color(series))),
        );
        painter.text(
            Pos2::new(rect.min.x + 30.0, y),
            egui::Align2::LEFT_CENTER,
            series_label(series, i),
            egui::FontId::proportional(10.0),
            theme.text_primary,
        );
    }
}
