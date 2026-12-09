//! FIG1/FIG2 painter tests: the unified engine renders every series type
//! into real egui shapes without panicking.

use egui::{Pos2, Rect, Vec2};
use matrust_studio::execution::GraphicsState;
use matrust_studio::figures::FiguresPanel;
use matrust_studio::theme::Theme;
use rustlab_plot::{Axes, Bar, Figure, Histogram, Line, Line3D, Scatter, Series, Surface};
use std::sync::Arc;

fn render(figures: &[Arc<Figure>]) -> usize {
    let ctx = egui::Context::default();
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 650.0))),
        ..Default::default()
    };
    let mut graphics = GraphicsState::default();
    let mut panel = FiguresPanel::default();
    let mut close = None;
    let mut new_figure = false;
    let output = ctx.run(raw, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            panel.show(
                ui,
                &Theme::dark(),
                &mut graphics,
                figures,
                &mut close,
                &mut new_figure,
            );
        });
    });
    output.shapes.len()
}

fn linspace(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| lo + (hi - lo) * i as f64 / (n - 1) as f64)
        .collect()
}

fn fig_with(series: Vec<Series>) -> Arc<Figure> {
    let mut fig = Figure::new(1);
    let mut ax = Axes::new(1);
    for s in series {
        ax.push_series(s);
    }
    fig.add_axes(ax);
    Arc::new(fig)
}

#[test]
fn painter_draws_2d_series_types() {
    let x = linspace(0.0, std::f64::consts::TAU, 64);
    let y: Vec<f64> = x.iter().map(|v| v.sin()).collect();
    // A NaN-delimited line exercises the pen-up path (quiver/stem style).
    let mut broken_x = x.clone();
    let mut broken_y = y.clone();
    broken_x[16] = f64::NAN;
    broken_y[16] = f64::NAN;

    let fig = fig_with(vec![
        Series::Line(Line::new("sin", broken_x, broken_y)),
        Series::Scatter(Scatter::new("pts", x.clone(), y.clone())),
        Series::Bar(Bar::new("bars", vec![1.0, 2.0, 3.0], vec![3.0, 5.0, 2.0])),
        Series::Histogram(Histogram::new("hist", y, 8)),
    ]);

    assert!(
        render(&[fig]) > 20,
        "expected many tessellated shapes for 2D series"
    );
}

#[test]
fn painter_draws_surface_and_line3d() {
    let rows = 8;
    let cols = 8;
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut z = Vec::new();
    for j in 0..rows {
        for i in 0..cols {
            let fx = i as f64 / (cols - 1) as f64;
            let fy = j as f64 / (rows - 1) as f64;
            x.push(fx);
            y.push(fy);
            z.push((fx * std::f64::consts::PI).sin() * (fy * std::f64::consts::PI).sin());
        }
    }
    let surface = Surface::new("surf", rows, cols, x, y, z);
    let line = Line3D::new(
        "traj",
        linspace(0.0, 1.0, 40),
        linspace(0.0, 1.0, 40),
        linspace(-1.0, 1.0, 40),
    );
    let fig = fig_with(vec![Series::Surface(surface), Series::Line3D(line)]);

    assert!(
        render(&[fig]) > 40,
        "expected surface quads and a 3D polyline to tessellate"
    );
}

#[test]
fn empty_figure_list_falls_back_without_panicking() {
    // No unified snapshots: the legacy painter must still render its hint.
    let shapes = render(&[]);
    assert!(shapes > 0, "legacy fallback should paint the canvas");
}
