//! Headless gallery gate and egui smoke tests for MatRust Studio Desktop (FIG6).
//!
//! Runs all 24 Math Gallery examples through `Session::exec`, verifies
//! unified `rustlab_plot::Figure` output, and asserts headless egui shape
//! tessellation via `FiguresPanel::show`.

use egui::{Context, Pos2, Rect, Vec2};
use matrust_studio::execution::Session;
use matrust_studio::figures::FiguresPanel;
use matrust_studio::math_gallery::GALLERY_ITEMS;
use matrust_studio::theme::Theme;

#[test]
fn test_gallery_headless_execution_produces_figures() {
    let mut session = Session::new();
    let mut passing = Vec::new();
    let mut zero_series = Vec::new();

    for item in GALLERY_ITEMS {
        let _ = session.exec("close('all');", None);
        let res = session.exec(item.script, None);
        assert!(
            res.error.is_none(),
            "Gallery script {} failed execution: {:?}",
            item.id,
            res.error
        );

        let total_series: usize = res
            .figures
            .iter()
            .flat_map(|f| f.axes.iter())
            .map(|a| a.series.len())
            .sum();

        if total_series > 0 {
            passing.push(item.id);
        } else {
            zero_series.push(item.id);
        }
    }

    assert_eq!(
        GALLERY_ITEMS.len(),
        24,
        "Total Math Gallery items should be 24"
    );
    // optim-fsolve and optim-linprog are pure numerical disp() examples with no plot calls.
    assert_eq!(
        zero_series,
        vec!["optim-fsolve", "optim-linprog"],
        "All 22 plotting gallery items must produce unified series; passing={}",
        passing.len()
    );
}

#[test]
fn test_egui_context_headless_smoke_shapes() {
    let ctx = Context::default();
    let theme = Theme::dark();
    let mut panel = FiguresPanel::default();
    let mut session = Session::new();

    for target_id in ["ode-vanderpol", "calc-helmholtz", "ode-lorenz"] {
        let _ = session.exec("close('all');", None);
        let script = GALLERY_ITEMS
            .iter()
            .find(|item| item.id == target_id)
            .unwrap_or_else(|| panic!("{target_id} must exist"))
            .script;

        let res = session.exec(script, None);
        assert!(
            res.error.is_none(),
            "{target_id} failed execution: {:?}",
            res.error
        );

        let mut figs = res.figures;
        let mut on_close = None;
        let mut on_new = false;
        let raw_input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        };

        let full_output = ctx.run(raw_input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                panel.show(ui, &theme, &mut figs, &mut on_close, &mut on_new);
            });
        });

        let shape_count = full_output.shapes.len();
        assert!(
            shape_count > 10,
            "{target_id} must produce substantial painted shapes, got {shape_count}"
        );
    }
}
