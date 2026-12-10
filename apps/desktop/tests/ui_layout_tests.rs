//! UI-LAYOUT tests: named presets, panel maximization, dock collapsing,
//! v1->v2 migration, and layout contract verification across resolutions.

use egui::{pos2, vec2, Rect};
use matrust_studio::app::MatStudioApp;
use matrust_studio::dock::{DockNode, DockTree, PanelId};
use matrust_studio::layout_contract::check_panel;
use matrust_studio::preferences::LayoutPreset;

#[test]
fn test_layout_preset_scripting_dimensions() {
    let tree = DockTree::scripting();
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    let rects = tree.collect_panel_rects(area);
    assert!(rects.iter().any(|(id, _)| *id == PanelId::Editor));
    assert!(rects.iter().any(|(id, _)| *id == PanelId::Figures));
    assert!(rects.iter().any(|(id, _)| *id == PanelId::CurrentFolder));
}

#[test]
fn test_layout_preset_gallery_ratios_and_figures_width() {
    let tree = DockTree::gallery();
    assert!(tree.is_open(PanelId::GalleryPrograms));
    assert!(tree.is_open(PanelId::MathGallery));
    assert!(tree.is_open(PanelId::Figures));

    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    let rects = tree.collect_panel_rects(area);
    let fig_rect = rects
        .iter()
        .find(|(id, _)| *id == PanelId::Figures)
        .expect("Figures must be visible in Gallery preset")
        .1;
    assert!(
        fig_rect.width() >= area.width() * 0.45,
        "Figures width {} must be >= 45% of {}",
        fig_rect.width(),
        area.width()
    );
}

#[test]
fn test_layout_preset_simulation_ratios_and_canvas_area() {
    let tree = DockTree::simulation();
    assert!(
        tree.left_collapsed,
        "Left dock must be collapsed in Simulation"
    );
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    let rects = tree.collect_panel_rects(area);
    let bd_rect = rects
        .iter()
        .find(|(id, _)| *id == PanelId::BlockDiagram)
        .expect("BlockDiagram must be visible in Simulation preset")
        .1;
    assert!(
        bd_rect.width() >= area.width() * 0.70,
        "BlockDiagram width {} must be >= 70% of {}",
        bd_rect.width(),
        area.width()
    );
    assert!(
        bd_rect.height() >= area.height() * 0.70,
        "BlockDiagram height {} must be >= 70% of {}",
        bd_rect.height(),
        area.height()
    );
}

#[test]
fn test_pure_maximize_and_restore_state() {
    let mut tree = DockTree::scripting();
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));

    tree.maximize_panel(PanelId::Editor);
    let rects = tree.collect_panel_rects(area);
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].0, PanelId::Editor);
    assert_eq!(rects[0].1, area);

    tree.restore_maximized();
    let restored_rects = tree.collect_panel_rects(area);
    assert!(restored_rects.len() > 1);
}

#[test]
fn test_dock_collapse_toggles() {
    let mut tree = DockTree::scripting();
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    let full_count = tree.collect_panel_rects(area).len();

    tree.left_collapsed = true;
    let collapsed_rects = tree.collect_panel_rects(area);
    assert!(collapsed_rects.len() < full_count);
    assert!(!collapsed_rects
        .iter()
        .any(|(id, _)| *id == PanelId::CurrentFolder));
}

#[test]
fn test_layout_history_and_reversion() {
    let mut app = MatStudioApp::default();
    assert!(app.previous_layout.is_none());

    app.switch_layout_preset(LayoutPreset::Gallery);
    assert!(app.previous_layout.is_some());
    assert!(app.dock_tree.is_open(PanelId::GalleryPrograms));

    assert!(app.restore_previous_layout());
    assert!(!app.dock_tree.is_open(PanelId::GalleryPrograms));
    assert!(app.previous_layout.is_none());
}

#[test]
fn test_dock_layout_migration_v1_to_v2_fixture() {
    let legacy = DockTree {
        root: DockNode::split_h(
            0.25,
            DockNode::leaf(PanelId::CurrentFolder),
            DockNode::split_h(
                0.65,
                DockNode::leaf(PanelId::Editor),
                DockNode::leaf_multi(vec![PanelId::Help, PanelId::MathGallery]),
            ),
        ),
        dragged_tab: None,
        drop_target: None,
        next_leaf_id: 0,
        maximized_panel: None,
        left_collapsed: false,
        right_collapsed: false,
    };
    // Serialize raw DockTree (without PersistedDockLayout wrapper) to simulate v1 JSON.
    let v1_json = serde_json::to_string(&legacy).unwrap();
    let migrated = DockTree::from_json(&v1_json).expect("v1 JSON must migrate");
    assert!(migrated.is_open(PanelId::GalleryPrograms));
    assert!(migrated.is_open(PanelId::MathGallery));
}

#[test]
fn test_layout_gate_contracts_all_presets_all_resolutions() {
    let presets = [
        ("Scripting", DockTree::scripting()),
        ("Gallery", DockTree::gallery()),
        ("Simulation", DockTree::simulation()),
    ];
    let sizes = [
        (900.0, 600.0),
        (1280.0, 800.0),
        (1564.0, 960.0),
        (1920.0, 1080.0),
    ];

    for (name, tree) in &presets {
        for &(w, h) in &sizes {
            let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            let rects = tree.collect_panel_rects(area);
            assert!(!rects.is_empty(), "{name} at {w}x{h} produced no rects");
            for &(panel_id, rect) in &rects {
                let violations = check_panel(panel_id, rect);
                assert!(
                    violations.is_empty(),
                    "{name} at {w}x{h} violated C2 for {panel_id:?}: {violations:?} (rect={rect:?})"
                );
            }
        }
    }
}
