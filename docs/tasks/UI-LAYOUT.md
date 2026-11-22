# TASK UI-LAYOUT: Pre-Check & Architecture Specification

- **Task**: UI-LAYOUT (Named Layout Presets, Panel Maximization, Gallery Docking, and Simulation Workflow)
- **Status**: `PRE-CHECK` (Awaiting Owner Approval — No Implementation Code Committed)
- **Branch**: `task/ui-layout` (branched from updated `main` at `69e5358` with `UI-CONTRAST` merged)
- **Target App**: `apps/desktop` (`MATSTUDIO`)
- **Governing Protocol**: `docs/AGENT-PROTOCOL.md` (P6, P7, P10, P11, P14), `docs/ENGINEERING-CHARTER.md`

---

## 1. Executive Summary & Goals

This specification defines the architectural plan for implementing the **UI-LAYOUT** system in MatRust Studio. It delivers responsive, workflow-focused layout presets, instant panel maximization, dock collapsing, seamless Math Gallery and Block Diagram integration, and compact panel headers, while strictly maintaining headless testability, schema migration, and layout gate contracts C1–C12.

### Primary Objectives:
1. **Named Layout Presets**:
   - `Scripting` (today's standard balanced scientific layout — default).
   - `Gallery` (Math Gallery explorer workflow: programs list in left dock, detail in center, figures occupying $\ge 45\%$ width).
   - `Simulation` (Block Diagram workflow: diagram occupying $\ge 70\%$ width and height, narrow auxiliary panels, collapsed file tree).
   - Controlled via `View > Layout` menu and ribbon `Layout` dropdown button.
   - `Reset Layout` restores the default `Scripting` preset.
2. **Gallery Preset Integration**:
   - Triggering "Math Gallery" introduces `PanelId::GalleryPrograms` as a new tab in the **LEFT dock**, placed next to `Current Folder` and automatically focused.
   - The central dock displays `PanelId::MathGallery` (program detail, mathematical background, and code preview).
   - The right dock allocates `Figures` at least **45% of total window width**.
   - Running any gallery example automatically shifts focus to the `Figures` tab.
3. **Simulation Preset Integration**:
   - Triggering "Block Diagram" gives the block diagram at least **70% of window width and height**.
   - Library, Properties, and Problems panels are arranged as narrow side/bottom docks.
   - `Current Folder` is collapsed to maximize computational canvas.
4. **Panel Maximization & Dock Collapsing**:
   - Any dock panel can be maximized via a dedicated tab bar button `[ ]` or by double-clicking the tab.
   - Pressing `Esc` or clicking the restore button restores the previous layout geometry.
   - Left and right docks can be independently collapsed/expanded from the `View` menu.
5. **Layout Freedom & Reversion**:
   - New setting: `"Switch layout automatically"` (default: `true`) in `Preferences` and `View` menu.
   - Command: `"Back to previous layout"` restores the previous layout snapshot so preset transitions are never forced or destructive.
6. **Compact Panel Design**:
   - Remove redundant, oversized headings below tabs in panels where the tab header already displays the title (`Current Folder`, `Workspace`, `Help & Documentation`, `Figures`).

---

## 2. Files to Touch

| File | Purpose & Proposed Changes |
| :--- | :--- |
| `apps/desktop/src/dock.rs` | Add `PanelId::GalleryPrograms`; define `PersistedDockLayout` v2 with schema migration; add pure maximize/restore functions; add `DockTree::scripting()`, `DockTree::gallery()`, `DockTree::simulation()`; implement tab bar maximize button, tab double-click, and `Esc` handling. |
| `apps/desktop/src/layout_contract.rs` | Register minimum dimensions for `PanelId::GalleryPrograms` in `PANEL_MIN`; verify C1–C12 contracts across all three presets at all supported window resolutions (900x600, 1280x800, 1564x960, 1920x1080). |
| `apps/desktop/src/preferences.rs` | Update `LayoutPreset` enum (`Scripting`, `Gallery`, `Simulation`); add `auto_switch_layout: bool` (default `true`); persist layout settings. |
| `apps/desktop/src/app.rs` | Add `previous_layout: Option<DockTree>` history snapshot; implement `View > Layout` menu and Ribbon `Layout` dropdown; wire automatic preset transitions for "Math Gallery" and "Block Diagram"; wire "Back to previous layout"; route `GalleryPrograms` to catalog list renderer; connect `Esc` shortcut to restore maximized panels. |
| `apps/desktop/src/math_gallery.rs` | Decompose `MathGalleryPanel` into two independent renderers: `show_programs_list` (for `PanelId::GalleryPrograms` in left dock) and `show_detail_and_code` (for `PanelId::MathGallery` in center dock), sharing synchronized selection state. |
| `apps/desktop/src/current_folder.rs` | Remove duplicated `ui.heading("Current Folder");` to achieve compact layout. |
| `apps/desktop/src/workspace_panel.rs` | Remove duplicated `ui.heading("Workspace");` to achieve compact layout. |
| `apps/desktop/src/help_panel.rs` | Remove duplicated `ui.heading("Help & Documentation");` to achieve compact layout. |
| `apps/desktop/src/figures.rs` | Remove duplicated `ui.heading("Figures");` to achieve compact layout. |
| `apps/desktop/tests/desktop_tests.rs` | Add unit tests for presets, pure maximization state, layout migration, and automatic switching history. |
| `apps/desktop/tests/gui_clean_tests.rs` | Verify ribbon and menu layout controls, compact toolbar spacing, and resolution checks. |
| `docs/test-manifest.txt` | Register all newly added unit and layout regression tests. |

---

## 3. New PanelId & Layout Data Model

### 3.1. Panel Identifiers (`PanelId`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PanelId {
    CurrentFolder,
    Editor,
    Workspace,
    CommandWindow,
    Figures,
    History,
    Help,
    AddOns,
    MathGallery,       // Central workspace: detail, formulas, code preview
    GalleryPrograms,   // NEW: Left dock tab: categorized program browser
    BlockDiagram,
}
```

- `PanelId::GalleryPrograms.title()` $\rightarrow$ `"Math Programs"` (or `"Gallery"`).
- `PanelId::GalleryPrograms.icon()` $\rightarrow$ `"[P]"`.

### 3.2. Pure Maximize & Dock Collapse Data Model

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DockTree {
    pub root: DockNode,
    pub maximized_panel: Option<PanelId>,
    pub left_dock_collapsed: bool,
    pub right_dock_collapsed: bool,
    #[serde(skip)]
    pub dragged_tab: Option<PanelId>,
    #[serde(skip)]
    pub drop_target: Option<(usize, DropZone)>,
    #[serde(skip)]
    pub next_leaf_id: usize,
}
```

#### Pure Helper Functions (Headless, Tested without `egui`):
- `pub fn maximize_panel(&mut self, panel: PanelId)`: Sets `self.maximized_panel = Some(panel)`.
- `pub fn restore_maximized(&mut self) -> bool`: Clears `self.maximized_panel`, returning `true` if a panel was restored.
- `pub fn is_maximized(&self) -> bool`: Returns `self.maximized_panel.is_some()`.
- `pub fn toggle_left_dock(&mut self)`: Toggles `self.left_dock_collapsed`.
- `pub fn toggle_right_dock(&mut self)`: Toggles `self.right_dock_collapsed`.

When `maximized_panel` is `Some(panel)`:
- `collect_leaf_rects(available_rect)` returns exactly one rect: `vec![(panel, available_rect)]`.
- Rendering renders only the maximized panel body, spanning 100% of the dock viewport, with a restore button `[^]` in the upper-right corner.

---

## 4. Preset Definitions as Exact Split Ratios

All presets are constructed as pure, deterministic binary trees (`DockNode::split_h` and `DockNode::split_v`):

```
+-----------------------------------------------------------------------------------------+
|                                1. SCRIPTING PRESET (Default)                            |
+----------------------+------------------------------------+-----------------------------+
| Current Folder (58%) | Editor (66%)                       | Help & Docs (55%)           |
|----------------------|                                    |-----------------------------|
| Workspace (42%)      |------------------------------------| Figures (45%)               |
|                      | Command Window & History (34%)     |                             |
| (Left: 20%)          | (Center: 57.6%)                    | (Right: 22.4%)              |
+----------------------+------------------------------------+-----------------------------+

+-----------------------------------------------------------------------------------------+
|                                  2. GALLERY PRESET                                      |
+----------------------+---------------------------+--------------------------------------+
| [Math Programs]      | Math Gallery Detail       | Figures (>= 45% width)               |
| [Current Folder]     | Formulas & Code Preview   |                                      |
| (Selected: Programs) |                           |--------------------------------------|
|                      |                           | Command Window / Workspace           |
| (Left: 20%)          | (Center: 35%)             | (Right: 45%)                         |
+----------------------+---------------------------+--------------------------------------+

+-----------------------------------------------------------------------------------------+
|                                 3. SIMULATION PRESET                                    |
+-------------------------------------------------------------------+---------------------+
| Block Diagram Editor Canvas (>= 70% width & height)               | Properties /        |
|                                                                   | Workspace (22%)     |
|                                                                   |                     |
|-------------------------------------------------------------------|                     |
| Problems & Diagnostics / Command Window (22% height)              |                     |
| (Left dock collapsed; Main Simulation Canvas >= 70%)              |                     |
+-------------------------------------------------------------------+---------------------+
```

### 4.1. Scripting Preset (`DockTree::scripting`)
- Equivalent to existing `DockTree::standard()`:
  - Left dock: width fraction `0.20`, split vertical `0.58` (Current Folder / Workspace).
  - Center-Right split: fraction `0.72` center, `0.28` right.
  - Center dock: vertical split `0.66` (Editor / Command Window + History).
  - Right dock: vertical split `0.55` (Help / Figures).

### 4.2. Gallery Preset (`DockTree::gallery`)
- Goal: Left dock displays Programs list; Center displays details & source code; Right dock gives Figures at least **45%** width.
- Construction:
  - **Left Dock** (`0.20` total width):
    - `DockNode::leaf_multi(vec![PanelId::GalleryPrograms, PanelId::CurrentFolder])` with `active_tab = 0` (`GalleryPrograms` focused, `Current Folder` one tab away).
  - **Center-Right Split** (`0.80` remaining width):
    - Split horizontal with fraction `0.4375` left, `0.5625` right:
      - **Center**: $0.80 \times 0.4375 = 0.35$ (**35.0%** total width). Contains `DockNode::leaf(PanelId::MathGallery)`.
      - **Right**: $0.80 \times 0.5625 = 0.45$ (**45.0%** total width). Vertical split `0.75` / `0.25`:
        - Top ($75\%$ height): `DockNode::leaf(PanelId::Figures)` (**Figures tab active**).
        - Bottom ($25\%$ height): `DockNode::leaf_multi(vec![PanelId::CommandWindow, PanelId::Workspace])`.
- Running an example:
  - Dispatches execution to interpreter worker.
  - Explicitly invokes `self.dock_tree.focus_panel(PanelId::Figures)`.

### 4.3. Simulation Preset (`DockTree::simulation`)
- Goal: Block Diagram Editor canvas occupies $\ge 70\%$ of window width and height; Current Folder collapsed; auxiliary panels narrow.
- Construction:
  - `left_dock_collapsed = true`.
  - Main area ($100\%$ width):
    - Split horizontal with fraction `0.78` left, `0.22` right:
      - **Center Split**: vertical split with fraction `0.78` top, `0.22` bottom:
        - **Top**: $78\%$ width $\times$ $78\%$ height ($\ge 70\%$ width and height guaranteed). Contains `DockNode::leaf(PanelId::BlockDiagram)`.
        - **Bottom**: $22\%$ height. Contains `DockNode::leaf_multi(vec![PanelId::CommandWindow, PanelId::History])`.
      - **Right Dock**: $22\%$ width. Contains `DockNode::leaf_multi(vec![PanelId::Workspace, PanelId::Help])`.

---

## 5. Persistence & Migration Plan

### 5.1. Versioned JSON Envelope (`PersistedDockLayout`)

To guarantee forward and backward compatibility, the serialized layout file `matrust_dock_layout.json` is wrapped in a versioned envelope:

```json
{
  "version": 2,
  "preset": "Scripting",
  "auto_switch_layout": true,
  "maximized_panel": null,
  "left_dock_collapsed": false,
  "right_dock_collapsed": false,
  "root": { ... }
}
```

### 5.2. Migration Pipeline
1. **Legacy Detection (v0 / unversioned)**:
   - If raw JSON lacks `"version"` field, deserialize via v1 `DockTree`.
   - Run `migrate_old_math_gallery(&mut tree)` to ensure any legacy placement in Help leaf is migrated to Editor leaf.
2. **Version 1 to Version 2 Migration**:
   - If `PanelId::GalleryPrograms` is missing from the tree, check if `PanelId::MathGallery` is present.
   - Insert `PanelId::GalleryPrograms` as a sibling tab next to `PanelId::CurrentFolder` in the left dock.
   - Initialize `version: 2`, `auto_switch_layout: true`, `maximized_panel: None`.
3. **Fixture Test Guarantee**:
   - Retain `test_math_gallery_dock_placement_and_migration`.
   - Add new test `test_dock_tree_migration_v1_to_v2_fixture()` testing upgrade of a committed v1 fixture (`tests/fixtures/dock_layout_v1.json`).

---

## 6. Layout Gate Contracts (C1–C12 Verification)

The pure headless contract checker in `apps/desktop/src/layout_contract.rs` enforces:
- **C1 (Container Ownership & Clip)**: Every panel body establishes a strict `PanelClip` preventing child widgets from painting outside panel boundaries.
- **C2 (Panel Minimum Floor)**:
  - `PanelId::GalleryPrograms`: minimum `(200.0, 140.0)`.
  - `PanelId::MathGallery`: minimum `(320.0, 200.0)`.
  - `PanelId::BlockDiagram`: minimum `(400.0, 300.0)`.
  - `PanelId::Figures`: minimum `(280.0, 200.0)`.
- **C3–C12 (Responsive Invariants)**:
  - Tested across all target resolutions: `900x600`, `1280x800`, `1564x960`, and `1920x1080`.
  - In `Gallery` preset at `1280x800`: Figures width $= 1280 \times 0.45 = 576.0\text{ px} \ge 280\text{ px}$ (clean).
  - In `Gallery` preset at `900x600`: Figures width $= 900 \times 0.45 = 405.0\text{ px} \ge 280\text{ px}$ (clean).
  - No panels overlap; all leaf rects partition the dock rect exactly within $0.5\text{ px}$ rounding tolerance.

---

## 7. Test Plan

All new layout logic will be thoroughly covered by pure unit tests before touching GUI code:

1. `test_layout_preset_scripting_dimensions()`: Pure verification of Scripting preset split fractions.
2. `test_layout_preset_gallery_ratios_and_figures_width()`: Verify Figures has $\ge 45\%$ width and `GalleryPrograms` is placed with `CurrentFolder`.
3. `test_layout_preset_simulation_ratios_and_canvas_area()`: Verify `BlockDiagram` has $\ge 70\%$ width and height, and left dock is collapsed.
4. `test_pure_maximize_and_restore_state()`: Verify `maximize_panel`, `restore_maximized`, and rect expansion without `egui`.
5. `test_dock_collapse_toggles()`: Verify collapsing left and right docks correctly redirects layout space to central workspace.
6. `test_layout_history_and_reversion()`: Verify "Back to previous layout" restores exact prior `DockTree` without data loss.
7. `test_dock_layout_migration_v1_to_v2_fixture()`: Verify automated migration of legacy v1 JSON fixture.
8. `test_layout_gate_contracts_all_presets_all_resolutions()`: Size-sweep across 900x600, 1280x800, 1564x960, and 1920x1080 for all 3 presets.
9. `test_compact_panels_toolbar_height()`: Verify removal of duplicated headings leaves clean, compact toolbars.

---

## 8. Potential Risks & Mitigations

| Risk | Impact | Mitigation Strategy |
| :--- | :--- | :--- |
| **Tab double-click vs single-click collision** | Clicking a tab might unintentionally trigger maximize if clicks are close. | Use egui's built-in `response.double_clicked()` check, which requires two clicks within the platform double-click interval on the same widget. |
| **Unintended auto-switching annoyance** | Power users may dislike presets changing when opening a panel. | Include `"Switch layout automatically"` checkbox (toggleable in View menu and Preferences) and immediate `"Back to previous layout"` shortcut/command. |
| **Legacy layout file corruption** | Malformed or older JSON persisted in temp files failing deserialization. | Wrap with fallback to `DockTree::scripting()` on parse failure; ensure v1 migration runs cleanly. |
| **Figures panel width starvation at 900x600** | Figures receiving less than 45% or violating minimum size at narrow screens. | Split size computation in `DockNode::split_h_sizes` respects `PANEL_MIN` clamp floor (`280px` minimum). |

---

## 9. Screenshot Plan

Headless / automation capture using `scripts/capture-math-gallery.ps1` (or dedicated capture script):
1. `layout_scripting_default_1280x800.png` — Standard balanced layout with compact headers.
2. `layout_gallery_preset_1280x800.png` — Left dock showing Math Programs tab; center showing formula/code; right showing Figures ($\ge 45\%$).
3. `layout_gallery_run_figure_focused_1280x800.png` — Output visualization after running example with Figures tab focused.
4. `layout_simulation_preset_1280x800.png` — Block Diagram canvas occupying $\ge 70\%$ of screen with collapsed folder tree.
5. `layout_maximized_editor_1280x800.png` — Editor maximized across full dock area.
6. `layout_maximized_figures_1280x800.png` — Figures maximized across full dock area.

---

## 10. The ONE Question for the User

> **In the `GALLERY` preset, when selecting a program in the left "Math Programs" tab, should the center "Math Gallery" tab display both the mathematical formulation card and the source code preview, or should clicking a program automatically open the script in the main `Editor` tab as well?**
