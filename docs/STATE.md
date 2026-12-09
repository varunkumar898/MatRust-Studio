# MatRust Studio / RustLab Project State

**Current branch:** `task/p3-per-subplot-interaction`
**Repository:** `https://github.com/varunkumar898/MatRust-Studio.git`
**Current commit:** `d0873a3` (`Merge pull request #55 from varunkumar898/task/p2-independent-axes-and-limits`)
**Date:** 2026-11-15
**Platform:** Windows 11 ARM64 (`aarch64-pc-windows-gnullvm`)
**Local stable toolchain:** Rust 1.99.1
**Declared MSRV:** Rust 1.88.0
**Verification status:** 
- Local default, all-features, and no-default-features test runs pass at **623/623/623** (net +4 unit and regression tests in Task P3).
- Master test manifest `docs/test-manifest.txt` exactly matches `cargo test --workspace -- --list` (623 named tests).
- `scripts/check_docs.py` verifies 0 privacy path leaks, 100% link resolution, and 242/249 builtin documentation coverage.
- `scripts/check_layout_gate.py` verifies canonical snapshot integrity, minimum panel bounds, and approval tracking.
- `scripts/verify.ps1` and `scripts/verify.sh` integrate `check_docs.py` and `check_layout_gate.py` as automated gates.
- `cargo fmt --all -- --check` passes cleanly.

## Current work: Wave 1 Task P3: Per-Subplot Interaction (`PARTIAL`)

- **Status: `PARTIAL` (Core `rustlab-plot` math verified; desktop GUI interaction wiring pending / `GUI: UNVERIFIED`).**
- **Branch `task/p3-per-subplot-interaction` + `P3-FIXUP`**: Select, hover, zoom and pan the subplot under the pointer; cursor readout; opt-in shared axes synchronization.
  - Implemented per-axes interaction model in `crates/rustlab-plot/src/lib.rs`:
    - Added `AxesInteraction` (`is_selected`, `is_hovered`, `cursor_data`, `nearest_point`, `view_offset`, `zoom_factor`) and `NearestPoint` on `Axes` (`#[serde(skip)]` and excluded from `PartialEq` in `P3-FIXUP`, verified by `axes_partial_eq_ignores_interaction` and `axes_serde_skips_interaction`).
    - Added coordinate mapping methods: `Axes::pixel_to_data`, `Axes::data_to_pixel`, `Axes::find_nearest_point`.
    - Added `Figure::compute_axes_rects` computing non-overlapping screen geometry for single and multi-subplot figures.
    - Added `Figure::hit_test_axes` mapping pointer screen coordinates `(px, py)` to the target axes.
    - Added `Figure::handle_pointer_move` updating per-axes hover, cursor data, and nearest point readout.
    - Added `Figure::handle_pointer_click` and `Figure::select_axes` managing per-axes selection and `current_axes`.
    - Added `Figure::zoom_subplot` and `Figure::pan_subplot` with opt-in shared axes limit synchronization (zooming/panning linked subplots moves linked axes together while leaving unlinked subplots untouched).
  - Enhanced desktop visualization in `apps/desktop/src/figures.rs`:
    - Added per-subplot hover border highlight and cursor coordinate readout `(x, y)` inside hovered subplot boundaries.
  - Added 4 integration and regression tests in `crates/rustlab-plot/tests/snapshot_tests.rs`:
    - `test_pointer_hit_test_maps_click_to_correct_axes`
    - `test_zooming_one_subplot_leaves_other_limits_unchanged`
    - `test_linked_axes_move_together_on_zoom_and_pan`
    - `test_cursor_readout_matches_data_value`
  - Workspace test count grew from 619 to 623 (+4 tests).

## Previous work: Wave 1 Task P2: Shared Axes and Limits / Independent Axes Properties

- **Branch `task/p2-independent-axes-and-limits`** (Merged in PR #55, commit `d0873a3`):
  - Implemented independent axes properties in `crates/rustlab-plot/src/lib.rs`:
    - Added `xticks`, `xticklabels`, `yticks`, `yticklabels` on `Axes`.
    - Added helper setters on `Axes` for limits, scales, ticks, grid, titles, labels, and legends.
    - Added `Figure::link_axes` and `Figure::unlink_axes`.
  - Updated SVG rendering in `crates/rustlab-plot/src/svg.rs`:
    - Enhanced `resolve_limits` to synchronize shared axes limits across linked axes.
    - Added `map_px` and `map_py` supporting both `Scale::Linear` and `Scale::Log` projections.
    - Implemented `render_legend` and `log_ticks`.
  - Added 4 unit and regression tests in `crates/rustlab-plot/tests/snapshot_tests.rs`.

## Previous work: Wave 1 Task P1: Subplot Rendering

- **Branch `task/p1-subplot-rendering`** (Merged in PR #54, commit `a139572`):
  - Implemented `SubplotPosition` with `single`, `spanning`, `grid_bounds`, and `compute_rect` in `crates/rustlab-plot/src/lib.rs`.
  - Added `subplot_pos`, `shared_x_with`, and `shared_y_with` on `Axes`.
  - Added `Figure::deterministic_axes()`, `Figure::subplot(m, n, p)`, and `Figure::subplot_spanning(m, n, indices)`.
  - Implemented multi-axes deterministic SVG layout in `crates/rustlab-plot/src/svg.rs` with `grid_lines_subplot` preventing neighbor bleeding and strict backward-compatible preservation of single default axes.
  - Updated `crates/rustlab-stdlib/src/plot_builtins.rs` `subplot_fn` to support 1-arg (`211`), 3-arg scalar (`2, 2, 3`), and 3-arg vector (`2, 2, [1, 2]`) with dimension validation and axes selection.
  - Updated `apps/desktop/src/figures.rs` to render all axes for multi-axes figures in their respective grid tiles.
  - Added golden SVG snapshot tests in `crates/rustlab-plot/tests/snapshot_tests.rs`.

## Previous work: Wave 0 Task L4: Layout Regression Gate (Auto)

- **Branch `task/l4-layout-regression-gate`** (Merged in PR #53, commit `a35d047`):
  - Defined `LayoutSnapshotManifest`, `ResolutionSnapshot`, and `PanelSnapshot` structures with serialization in `apps/desktop/src/layout_contract.rs`.
  - Added `docs/snapshots/layout-geometry.json` storing approved canonical panel rects across 900×600, 1280×800, and 1920×1080.
  - Implemented `verify_snapshot_integrity` and `compare_snapshots` asserting per-panel minimum floors, containment within container bounds, and pairwise non-overlapping geometry.
  - Added unit test `layout_snapshot_matches_canonical_and_satisfies_minimums` comparing live layout against canonical snapshot (with `UPDATE_LAYOUT_SNAPSHOTS=1` regeneration support).
  - Added negative unit tests:
    - `layout_snapshot_negative_test_fails_when_panel_leaves_minimum_rect`: Proves check fails when a panel leaves its declared minimum rect.
    - `layout_snapshot_negative_test_detects_geometry_drift`: Proves check fails on unapproved geometric rect drift.
  - Implemented `scripts/check_layout_gate.py` (with `--self-test` coverage) verifying snapshot integrity and ensuring modifications require explicit approval rationale (`[layout-approved]`).
  - Integrated `Layout Regression Gate` into `.github/workflows/ci.yml`, `scripts/verify.ps1` (Step 11), and `scripts/verify.sh` (Step 8).

## Previous work: Wave 0 Task L3: Responsive Layout Fixes

- **Branch `task/l3-responsive-layout-fixes`** (Merged in PR #52, commit `fe235b4`):
  - Responsive split clamping in `apps/desktop/src/dock.rs` (`min_width`, `min_height`, `split_h_sizes`, `split_v_sizes`).
  - Kept standard dock preset intact while guaranteeing panel minimums across all supported sizes: 900×600, 1280×800, and 1920×1080.
  - Responsive global search box in `apps/desktop/src/app.rs` with clamped width and dynamic hint text.
  - Cleaned bracket prefixes `[D]`, `[E]` from tab headers, drag preview chips, and View menu checkboxes.
  - Added automated test `three_size_geometry_panels_satisfy_bounds_and_no_overlaps` in `apps/desktop/src/layout_contract.rs`.
  - Refreshed real-window captures at all 3 supported sizes in `docs/screenshots/l3/`.

- **Branch `task/l2-layout-probe-checks`** (Merged in PR #51, commit `5fb3c49`):
  - Implemented `LayoutProbe` and `check_layout_full` for structured violation reporting.
  - Added pure read-only `DockNode::collect_leaf_rects` and `DockTree::collect_panel_rects`.
  - Added `PanelClip` C1 container check preventing child paint bleed into neighbors.
  - Added `PANEL_MIN` table and verified all 7 rows below and at/above threshold.
  - Implemented `run_size_sweep` and `generate_capture_report` for L-C size sweep evaluating 900×600, 1280×800, and 1920×1080.
  - Implemented `check_mutation` verifying L-E element mutation in all 4 quadrant directions.

## Previous work: Wave 0 Task L1: Layout Audit (Read-Only)

- **Branch `task/l1-layout-audit`** (Merged in PR #50, commit `6793ca1`):
  - Desktop layout contract audit against rules C1–C12.
  - Real-window captures at supported sizes: 900×600, 1280×800, 1920×1080.
  - Comprehensive C1–C12 verdict table in `docs/layout-audit.md`.

## Previous work: Wave 0 Task H1: Repository Hygiene & Truth Audit

- **Branch `task/h1-hygiene-truth-audit`** (Merged in PR #49, commit `4950614`):
  - Zero personal paths or secrets across all tracked files.
  - Test manifest synchronized with workspace count (599 named tests).
  - Synchronized `README.md` test counter claim to 599.
  - Integrated `scripts/check_docs.py` into `scripts/verify.ps1` (Step 10) and `scripts/verify.sh` (Step 7).

## Previous work: Milestones M11 & M12: C Code Generation & Workflow Polish

- **Branch `feat/m11-m12-codegen-workflow`**: Implements ISO C99 allocation-free code generation, MNA linear solver in C, parameter sweep engine, multi-level undo/redo, simulation cancellation, and release notes.
- **Milestone M11 (ISO C99 Code Generation)**:
  - `crates/mlapp-sim/src/codegen.rs`: Generates ANSI/ISO C99 header, implementation, and standalone runner.
  - Allocation-free guarantee: Exactly 0 calls to dynamic heap allocators (`malloc`, `free`, `calloc`, `realloc`).
  - MNA circuit solver: Static companion conductance matrix stamping and in-place dense LU solver with row partial pivoting.
  - CLI subcommand: `mlapp-cli codegen <model.json> [--out-dir <dir>] [--name <model_name>]`.
  - Tests: `test_codegen_signal_model_allocation_free`, `test_codegen_circuit_mna_solver`, `test_codegen_validation_failure_on_error_diagram`, `test_codegen_gcc_compilation_if_available`.
- **Milestone M12 (Workflow Polish & Final Release)**:
  - `crates/mlapp-sim/src/sweep.rs`: Parameter sensitivity and sweep engine running batch simulations across component variations.
  - CLI subcommand: `mlapp-cli sweep <model.json> --block <sid> --param <name> --values <v1,v2,v3> [--out-dir <dir>]`.
  - Desktop Editor Polish: Multi-level undo/redo (`undo_stack`, `redo_stack`, `push_undo_state`, `undo`, `redo`) and thread-safe cancellation flag (`sim_cancel_flag`, `cancel_simulation`) in `apps/desktop/src/block_diagram_editor.rs` strictly preserving UI/UX layout.
  - Release Notes: `docs/RELEASE-NOTES-M12.md` documenting completion of Milestones M0 through M12.
  - Tests: `test_parameter_sweep_gain_variation`, `test_parameter_sweep_resistor_divider`, `test_parameter_sweep_invalid_target_error`, `test_cli_codegen_command`, `test_cli_sweep_command`.

## Previous work: Milestone M10: Worked Examples & Documentation

- **Branch `feat/m10-examples-docs`**: Implements 8 canonical worked example simulation models with physical and analytical verification, comprehensive simulation architecture and MNA theory documentation, claims matrix, and updates to the engineering charter.
- **8 Reference Example Models (`examples/models/*.json`)**:
  1. `rlc_transient.json`: 2nd-order underdamped series RLC transient step response.
  2. `rectifiers.json`: Half-wave diode rectifier with capacitive smoothing filter.
  3. `buck_converter.json`: Closed-loop step-down switched-mode DC-DC power supply with PWM and PID control.
  4. `boost_converter.json`: Step-up switched-mode DC-DC converter operating in continuous conduction mode.
  5. `inverting_opamp.json`: Closed-loop inverting operational amplifier macro-model with dominant-pole compensation.
  6. `non_inverting_opamp.json`: Closed-loop non-inverting operational amplifier configuration.
  7. `dc_motor.json`: Electromechanical PMDC servomotor with closed-loop PI velocity control.
  8. `voice_coil_actuator.json`: Resonant linear electromagnetic transducer with back-EMF damping.
- **Analytical & Physical Oracle Test Suite (`crates/mlapp-sim/tests/examples_tests.rs`)**:
  - `test_example_rlc_transient`: Matches closed-form analytical solution and peak overshoot $V_{peak} \approx 15.266\text{ V}$ to $< 0.1\text{ V}$.
  - `test_example_rectifiers`: Verifies diode forward voltage drop $V_p - V_f = 9.3\text{ V}$ and ripple formula $\Delta V \approx 1.86\text{ V}$.
  - `test_example_buck_converter`: Verifies closed-loop output regulation to $5.0\text{ V} \pm 5\%$ and continuous conduction.
  - `test_example_boost_converter`: Verifies voltage boost from $12\text{ V}$ to steady-state mean $> 22\text{ V}$.
  - `test_example_inverting_opamp`: Verifies theoretical gain $A_v = -R_f / R_1 = -10.0\text{ V}$ within $1\text{ mV}$.
  - `test_example_non_inverting_opamp`: Verifies theoretical gain $A_v = 1 + R_f / R_1 = 11.0\text{ V}$ within $1\text{ mV}$.
  - `test_example_dc_motor`: Verifies closed-loop velocity setpoint tracking $\omega \to 50.0\text{ rad/s}$ with $< 0.1\%$ error.
  - `test_example_voice_coil_actuator`: Verifies bounded physical oscillations and electromagnetic back-EMF damping.
- **Documentation Suite**:
  - `docs/examples/*.md`: Dedicated documentation for each of the 8 models with schematics, derivations, and test mapping.
  - `docs/simulation-design.md`: Full architectural description of signal flow, MNA solver, hybrid bridges, switching iteration, and zero-allocation pre-factorization.
  - `docs/theory/mna.md`: Mathematical formulation, companion stamps for linear and nonlinear elements, LU pivoting, and degeneracy diagnostics.
  - `docs/ENGINEERING-CHARTER.md`: Updated with `W-CHATTER`/`E-CHATTER` limits, $R_{off}$ finite conductance requirement, `PowerMeasurement` 5-output spec with $DPF$, `schema_version 4` strict rules, and full 26-code diagnostics catalog.
  - `docs/CLAIMS.md`: Exhaustive matrix mapping every charter capability to exact test cases.

## Previous work: Milestone M9: Error Finding & Diagnostics

- **Branch `feat/m9-error-finding`**: Implements proactive static compile-time and topological diagnostics, a unified diagnostic catalog of 26 canonical error/warning/info codes, the `apply_fix` automated repair engine with 1-level undo, the `mlapp-cli check` subcommand, and the desktop editor "Problems" panel.
- **Topological & Static Diagnostic Engine**:
  - `E-FLOAT`: Detects floating nets and electrical islands lacking a DC conductance path to Ground (Node 0); provides autofix `AddGroundToNet`.
  - `E-VLOOP`: Topological cycle detection across ideal voltage sources (`DcVoltageSource`, `AcVoltageSource`, `VCVS`, `CurrentSensor`) without series impedance violating KVL; provides autofix `InsertSeriesResistor`.
  - `E-ICUT`: Topological cut-set analysis detecting isolated current sources or current source series cut-sets violating KCL; provides autofix `InsertParallelResistor`.
  - `E-PORT` & `W-PORT`: Port connectivity validation. Strict error `E-PORT` in `schema_version >= 4`, warning `W-PORT` with default 0 in `schema_version < 4`; provides autofix `ConnectPortToDefaultZero`.
  - `E-MULTI` & `W-MULTI`: Multiple lines driving a single input port without a Summer or Mux. Strict error in schema 4, warning in older schemas.
  - `W-STEP`: Heuristic warning when solver step size $h > 2 \cdot \tau_{min}$ where $\tau_{min} = \min(RC, L/R)$ across connected reactive components.
  - `E-SINGULAR`: Enhanced runtime LU failure reporting mapping the singular row directly to the offending circuit node or branch equation.
- **Autofix Engine (`apply_fix`)**:
  - Atomic diagram repairs: `AddGroundToNet`, `InsertSeriesResistor`, `InsertParallelResistor`, `ConnectPortToDefaultZero`.
  - Integrated with 1-level undo (`undo_diagram`) for safe revert.
- **CLI Subcommand (`mlapp-cli check`)**:
  - `mlapp-cli check <file.json> [--json]`: Outputs formatted diagnostic table or machine-readable JSON. Exit codes: 0 (clean), 1 (warnings only), 2 (errors).
- **Desktop UI Problems Panel**:
  - Top toolbar toggle button `Problems (N)`.
  - Clicking a problem centers and highlights the offending block on the canvas.
  - Single-click "Fix" button applies autofix, re-checks diagnostics, and enables "Undo Fix".

## Previous work: Milestone M8: Measurements

- **Branch `feat/m8-measurements`**: Implements measurement blocks (`Rms`, `Mean`, `PowerMeasurement`, `Thd`) in signal library category "Measurements", spectrum analysis tools (FFT/DFT), and RFC 4180 CSV export with formula injection escaping.
- **Windowed Processing & Numerics**:
  - Sliding-window buffers parameterized by `FundamentalFrequency` ($f > 0$) and `SampleTime` ($T_s > 0$), computing $N_w = \text{round}(1 / (f \cdot T_s))$. Enforces $N_w \ge 4$ (`E-PARAM`) and checks integer period alignment $|T/T_s - N_w| \le 10^{-6} N_w$ (emits `W-WINDOW` if fractional).
  - High-precision Neumaier summation eliminates numerical drift across $10^6+$ steps without floating-point cancellation, with periodic exact recomputation every $N_w$ steps.
  - Zero direct feedthrough: 1-sample latency across all measurement blocks, breaking algebraic loops and counting as state blocks (`E-ALG`, `W-DELAY`).
- **Power & Harmonics**:
  - `PowerMeasurement`: 2 inputs ($V, I$), 5 outputs: Active Power ($P$), Fundamental Reactive Power ($Q_1$), Apparent Power ($S$), Power Factor ($PF$), Displacement Power Factor ($DPF$). Uses passive sign convention ($Q_1 > 0$ for inductive lag).
  - `Thd`: Discrete Fourier series extraction up to $H \le \lfloor(N_w-1)/2\rfloor$ harmonics (clamped with `W-THD-LIMIT` if $H > \lfloor(N_w-1)/2\rfloor$). Computes $\text{THD} = \sqrt{\sum_{h=2}^H V_h^2} / V_1$. Emits info diagnostic `I-THD-NOFUND` when fundamental component is zero.
- **Spectrum Analysis & Windows**:
  - Radix-2 Cooley-Tukey FFT for power-of-2 window sizes with direct DFT fallback for arbitrary $N$.
  - Window functions: `Rectangular`, `Hann`, `FlatTop`.
  - Output format: frequency, amplitude, phase, and power spectrum.
- **CSV Export**:
  - RFC 4180 standard compliant, shortest unambiguous float representation, formula injection escaping (prepends `'` to leading `=`, `+`, `-`, `@`).
- **Zero Allocations**:
  - Pre-allocated internal buffers; verified 0 heap allocations during 10,000 steps of simulation with all measurement blocks active.
- **Desktop UI**:
  - Palette updated with "Measurements" category: `[RMS]`, `[AVG]`, `[P-Q]`, `[THD]`.
  - Scope tab includes "Spectrum" analysis sub-view with window functions, dB scale, peak/fundamental/THD readout.
  - Export CSV button added with file dialog.

## Previous work: Milestone M7: Bridges and Hybrid Coupling

- **Branch `feat/m7-sensors-sources`**: Implements bridge components connecting continuous signal-flow and physical electrical domains (`VoltageSensor`, `CurrentSensor`, `VoltageControlledVoltageSource`, `VoltageControlledCurrentSource`).
- **Voltage Sensor (`VoltageSensor`)**: Possesses two electrical terminals ($p, n$) and one signal output (port 0). Has ideal infinite input impedance ($G_{in} = 0$), adding no conductance or matrix row to MNA equations. Measures differential voltage $v = V_p - V_n$ in Volts.
- **Current Sensor (`CurrentSensor`)**: Possesses two electrical terminals in series and one signal output (port 0). Ideal ammeter with zero internal resistance ($V_p - V_n = 0$), stamped identically to an independent 0 V voltage source ($E = 0$) augmenting MNA by 1 auxiliary branch current row. Measured branch current $i$ is output to the signal domain in Amperes.
- **Controlled Voltage Source (`VoltageControlledVoltageSource` / `VCVS`)**: Possesses one signal input (port 0) and two electrical terminals ($p, n$). Dynamic branch equation $V_p - V_n = K \cdot u(t_k)$ stamped into auxiliary voltage source row of MNA RHS.
- **Controlled Current Source (`VoltageControlledCurrentSource` / `VCCS`)**: Possesses one signal input (port 0) and two electrical terminals ($p, n$). Injected current $I = G_m \cdot u(t_k)$ injected directly into nodal current vector $J$ ($J_p \mathrel{+}= I$, $J_n \mathrel{-}= I$) without augmenting matrix dimension.
- **Sampling & Hold Policy (Charter Decision D4/D5)**: Controlled source inputs ($u$) and switch controls are sampled at the start of step $k$ ($t_k$) from signal outputs and held constant across the step (Zero-Order Hold). Sensor outputs ($v, i$) are read at the completion of step $k$ from the MNA solution. Continuous signal states in fixed-step solvers observe held sensor values across internal stages (coupling accuracy $O(h)$).
- **Direct Feedthrough Algebraic Loop Detection (`W-DELAY`)**: Direct sensor-to-source or sensor-to-switch paths without an intervening state block (`UnitDelay`, `Integrator`, `ZeroOrderHold`, strictly proper transfer function) emit warning `W-DELAY` and insert a 1-step unit delay ($z^{-1}$ hold) to break instantaneous algebraic dependency.
- **Zero Heap Allocations**: Verified by `alloc_test` (5 tests passing) over 10,000 steps of sensors and controlled sources operation (0 allocations).
- **Desktop UI Integration**: Electrical palette updated with 4 new bridge blocks, short labels `(V)`, `(A)`, `(K*u)`, `(Gm*u)`, hybrid port geometry rendering with top signal pin (port 2) and left/right electrical terminals (ports 0/1).
- **Analytical Oracles**:
  - Resistive divider voltage measurement parity ($5.0\text{ V}$, error $< 10^{-10}$).
  - Series circuit current measurement parity ($0.020\text{ A}$, error $< 10^{-10}$, ammeter drop $< 10^{-10}\text{ V}$).
  - Ammeter insertion parity (exact bit-level parity $< 10^{-12}$ between circuits with and without CurrentSensor).
  - VCVS linear gain parity ($2.5\text{ V} \times 4.0 = 10.0\text{ V}$).
  - VCCS transconductance parity ($3.0\text{ V} \times 0.05\text{ A/V} \times 200\,\Omega = 30.0\text{ V}$).
  - Direct algebraic loop triggering `W-DELAY` diagnostic warning.
  - Closed-loop inverting op-amp macro-model with dominant-pole integrator ($V_{out} = -10.0\text{ V}$ to $< 10^{-4}$).

## Previous work: Milestone M6: Piecewise-Linear & Switching Circuits

- **Branch `feat/m6-nonlinear-circuits`**: Implements piecewise-linear semiconductor elements (Diode) and controlled switching elements (Ideal Switch) within Modified Nodal Analysis (MNA), fully hardened with follow-ups F1-F7.
- **Diode Piecewise-Linear Model**: Two-terminal element with parameters `ForwardVoltage` ($V_f \ge 0$), `OnResistance` ($R_{on} > 0$), and `OffResistance` ($R_{off} > R_{on}$). In ON state, stamps conductance $G_{on} = 1/R_{on}$ and companion current source $I_{eq} = G_{on} V_f$; in OFF state, stamps $G_{off} = 1/R_{off}$ and $I_{eq} = 0$. Knife-edge threshold behavior: strict $v_D > V_f$ for OFF->ON and $i_D < 0$ for ON->OFF.
- **Ideal Switch Model**: Three-terminal element (positive terminal $p$, negative terminal $n$, signal control port `ctrl`) with parameters $R_{on}$, $R_{off}$, and `Threshold`. Switched by signal output of driving blocks with threshold comparison ($u_{ctrl} \ge \text{Threshold}$ is ON; $u_{ctrl} < \text{Threshold}$ is OFF). Control is sampled at the start of each step and held constant (1-step ZOH latency).
- **Within-Step Fixed-Point Iteration & Chattering Policy**: Diode and switch conduction states resolved self-consistently (up to 100 iterations) per simulation step. $A \to A$ is convergence. Limit cycles of length $\ge 2$ deterministically retain previous step's switch states, emit warning `W-CHATTER` naming cycling device SIDs and time $t$, and continue. Persistent limit cycles exceeding 100 consecutive steps escalate to error `E-CHATTER`.
- **Fast-Path Matrix Pre-factorization & Scratch Fallback**: All $2^{N_s}$ matrix topologies pre-factored at compile time for circuits with $N_s \le 10$ ($2^{N_s} \le 1024$) and table memory $\le 64$ MB across $A_{init}$, $A_{BE}$, and $A_{Trap}$. For $N_s > 10$ or table memory $> 64$ MB, cleanly falls back to pre-allocated in-place scratch LU decomposition emitting diagnostic `I-SLOW`, maintaining 100% zero per-step heap allocations and bit-exact parity (< 1e-12).
- **Zero Heap Allocations**: Verified by `alloc_test` (4 tests passing) over 10,000 steps of diode/switch operation (0 allocations).
- **Component State & Signal Logging**: Logs branch voltages (`{name}.v`), branch currents (`{name}.i`), and component states (`{name}.state` as $1.0$ for ON, $0.0$ for OFF).
- **Analytical Oracles & LU Hardening**: Half-wave rectifier with resistive load (conduction angle and peak $V_{peak} - V_f$), half-wave rectifier with smoothing capacitor ($RC$ ripple), diode voltage clipper ($V_{bias} + V_f$), ideal switch modulated by step control, buck converter freewheeling diode & switch in CCM/DCM, switch chattering limit cycle detection, full-wave diode bridge rectifier; 6 new LU hardening tests (multi-swap 4x4/5x5, 50 random LCG systems, permutation, singular column naming, multiple RHS vectors, 1x1 scalar).
- **Second-Order Convergence Rate**: Verified Trapezoidal companion models achieve ratio $E(h)/E(h/2) \approx 3.989$ ($O(h^2)$) on linear circuits. Switching events introduce localized $O(h)$ errors resolved to step size.
- **Known Limitations (Deferred to M6b)**: Switching instants resolved to step size ($O(h)$); thyristor and event localization (bisection + Backward Euler restart) deferred to Milestone M6b.

- Branch `gui/polish-1` created from `main` @ `425f54e` (master prompt v2, S-step plan).
- **S1 GUI inventory + audit COMPLETE** (no code changed): `docs/gui-audit.md` documents
  the full panel/control inventory of `apps/desktop`, a real-window capture walk
  (`docs/screenshots/before/*.png`), runtime findings (duplicate egui ScrollArea id
  `B61C`, editor tab-bar duplicates, gutter desync, toolstrip overflow, trademark window
  title, missing run-example and 38/225 help coverage, no-Stop cancellation path in plain
  runs, %TEMP% layout persistence, and one repo-hygiene bug: workspace tests rewrite
  `docs/builtins.txt` and re-zip a fixture). Baseline verification from this step: 351/351/351
  pass (verification log not retained in this repository; CI is the source of truth).
- **S2@C1 test hygiene COMPLETE** (commit `9ea305c`): all six test-suite writers that
  touched repo files (`docs/builtins.txt`, `docs/SUPPORTED_FUNCTIONS.md` on UPDATE_DOCS=1,
  `fixtures/sample_models/simple_feedback.slx`, the four `fixtures/sample_apps/*.mlapp`,
  and the T-ENTROPY screenshot) now write only to `%TEMP%`; `docs/builtins.txt` is verified
  read-only against the live registry (225 names under full defaults; drift is a loud test
  failure instead of a silent rewrite). `scripts/verify.ps1` gained step 10: the run fails
  on any working-tree dirt. From-clean log summarized in
  `docs/VERIFICATION.md` (historical SHA-256
  `09287F07129071D3FE34ADBA131D984FB4E4273150F1078B2C76FE7E417F571E`), still 351/351/351
  and all 351 manifest entries present.
- **S2@C2 audit reconciliation COMPLETE**: six owner-screenshot items reconciled in
  `docs/gui-audit.md` section 12 (constants NOT reproduced — engine truth: `true`/`false`
  builtins only; "No active file" confirmed as a PATH-based condition bug; dot-entries,
  Help clip, Figures hint recorded) and BACKLOG 6.1-6.6 appended.
- **S2@C3 code steps COMPLETE**: C3a rename (`774d6f1`), C3b watermark/title (`5d0b301`),
  C3c demo-content removal (`fcdc88d`). Final from-clean verification: steps 5/6/7
  pass-sums 351/351/351, all 351 manifest entries present, working-tree gate green
  (verification log not retained in this repository; CI is the source of truth).
  After-screenshot captured at 1280x720 (`docs/screenshots/after/desktop_1280x720.png`,
  SHA-256 `CFB1018FE5CE9F9461D5FC8CFBD8E8C868E86C2B24FF6CE63B9EEA4BD5D63C82`): title
  "MATSTUDIO", empty editor, single-line command-window hint, no watermark overlays;
  remaining known red ribbons (ScrollArea B61C duplicates) belong to S3 as documented.
- **S3 COMPLETE** (owner approved S2 with "proceed"): id hygiene + dot-entry
  policy. Commits: `af930a2` (G5 id hygiene: salted both unsalted ScrollAreas —
  the B61C pair — per-row `push_id` in Workspace/Current Folder/Help/Add-Ons
  lists, station-scoped `.id()` on the block-params modal; note: egui 0.31's
  `Window` takes `.id(Id)`, ScrollArea takes `.id_salt(...)`), `f153d9c`
  (Current Folder hides dot-entries by default with a per-session `Hidden`
  checkbox, BACKLOG 6.2; +1 test `hidden_filter_is_dotfile_only`; manifest
  regenerated: 351 -> 352 names), `67f9126` (capture-script fix: window find
  now filters by the launched process id because the terminal window's title
  also starts with "MATSTUDIO"; first S3 capture had grabbed — and moved — the
  wrong window; + runtime evidence shot).
  Runtime evidence pair (both read in-session): BEFORE
  `docs/screenshots/after/desktop_1280x720.png` (99036 B, SHA-256
  `CFB1018FE5CE9F9461D5FC8CFBD8E8C868E86C2B24FF6CE63B9EEA4BD5D63C82`) shows red
  "First use of ScrollArea ID B61C" in Current Folder and "Second use of
  ScrollArea ID B61C" in Command Window over `.git/.github/.re-ghidra` rows;
  AFTER `docs/screenshots/s3-ids/desktop_1280x720.png` (93120 B, SHA-256
  `B2E79E0D110C3DD79AD0A51FD3F8CDB8C8DD6A937E50987EC0D47979BD6FD931`) shows zero
  ribbons, no dot-entries (list starts at `apps`), and the Hidden checkbox.
  egui 0.31.1 findings (recorded in audit section 5 + BACKLOG 6.4): duplicate-id
  warnings are `warn_on_id_clash` debug-build paint only
  (`egui-0.31.1/src/memory/mod.rs:278-281`), no `Context::warnings()` API and no
  log channel — a logger wiring cannot capture them; screenshots of debug
  builds are the verification channel, and the hover-visited sweep across
  panels/overlays moves to the W-suite step (needs interactive input).
  Desktop-crate test runs during S3: 19 -> 20 (lines 1+0+19+0 per binary, then
  +1 new unit test), build/fmt clean; workspace count now 352 (manifest
  snapshot `docs/test-manifest.txt`).
- **Takeover session (2026-11-04 13:46-14:0x, this block):** the owner asked to
  resume, open the app, and confirm everything works. During verification,
  file-hash probes caught a SECOND writer (the parallel Antigravity/Gemini
  agent) actively editing sources (editor.rs content flip mid-read;
  current_folder.rs grew 23 KB -> 37 KB across three hashes; one torn save
  failed to compile). Owner closed it; after 14:05:21 no further foreign
  writes were observed (30 s stability windows, then 2+ min quiet). The
  takeover session verified: desktop tests 61/61
  (`docs/VERIFICATION.md`), clippy
  `-D warnings` clean, manifest exact parity 393/393, and captured real-window
  screenshots at 1280x720 / 1920x1080
  (`docs/screenshots/gui-editor/after/`, SHA-256 prefixes `CCA4ADC994589B05` /
  `2F7A97262C88BD56`) confirming the single-window, all-panels-visible, ASCII
  clean layout (verification log not retained in this repository; CI is the source of truth).
- Next: proposal — S4 = editor duplicated Run-Section blocks + emoji sweep +
  toolstrip overflow; input-handling fixes (Command-Window focus steal, global
  Ctrl+C intercept, completion popup arrows, gutter row keys) are a separate
  step needing interactive verification (currently recorded in audit section 5).
  STOPPED for owner approval of the S3 report.
- **S4 prior-session work STAGED (this session, commits `4809d9b`, `ecc7baa`,
  `3059f72`)**: the working tree was found with a large coherent uncommitted
  batch (editor rewrite + `actions`/`syntax`/`ui_registry` modules, ribbon
  registry audit, project-aware Current Folder, `editor_gui_tests` /
  `gui_clean_tests` suites, rfd folder-picker dependency, evidence logs).
  Per R14 honesty: this was NOT written this session; it was verified green
  this session (fmt, clippy `-p matrust_studio` 0 warnings, full workspace
  `cargo test` exit 0) and committed as its own labeled commits so later work
  sits on a green base. gui-editor milestone note at `docs/milestones/gui-editor.md`.
- **S5 file tree + cloud dialog COMPLETE (commit `73495c2`)**, owner-requested
  feature step on `gui/polish-1`:
  - Current Folder gained a **Tree view** (default on) with a `Tree view` /
    `List view` toggle button (`current_folder.view` control): whole-project
    structure rooted at the project root, folders expand in place via `[-]`/
    `[+]` toggles, children are read from disk only while expanded, hard caps
    (depth 24) shared with the totals walk; double-click opens files in the
    editor, single click selects. Flat list behavior preserved exactly.
  - **Whole-project totals** line: `project: N folders, M files` under the
    project root, respecting the Hidden toggle, capped at 65,536 entries
    (`+` suffix when truncated), cached and recomputed lazily.
  - **Auto-refresh on save**: all three editor save sites (Ctrl+S, File menu,
    EDITOR ribbon) now route through `MatStudioApp::save_active_doc`, which
    invalidates the totals cache; the list itself re-reads the disk every
    frame, so files created inside the app appear immediately.
  - **Cloud Drives dialog** (File menu → `Cloud Drives...`): OneDrive,
    Google Drive, Dropbox, iCloud Drive rows with detected-sync-folder
    status, one-click Open, official sign-in/download hyperlinks (browser),
    and an `Open any folder...` picker for custom locations (covers Google
    Drive desktop's mounted drive letter). SECURITY MODEL: MATSTUDIO never
    sees or stores passwords/tokens; sign-in happens in the provider's own
    app or browser; synced folders are read as ordinary local folders.
    New module `apps/desktop/src/cloud_accounts.rs` with pure, tested
    detection (`detect_sync_folder` takes an injected env lookup).
  - +6 new lib tests (3 `current_folder` tree/totals, 3 `cloud_accounts`
    detection). Tests never decrease: manifest regenerated **352 -> 393**
    (the +41 delta = +6 this session, +35 staged prior-session tests).
  - In-app OAuth sign-in is deliberately NOT implemented (would require an
    owner-registered OAuth client id per provider; no credentials may be
    invented) — recorded in BACKLOG section 7.

## Test counts

| Configuration | Passed | Failed | Manifest match |
| :--- | ---: | ---: | :--- |
| Default features | 503 | 0 | Exact (503 / 503) |
| `--all-features` | 503 | 0 | Exact (503 / 503) |
| `--no-default-features` | 503 | 0 | Exact (503 / 503) |

`docs/test-manifest.txt` lists all 503 tests. The CI test-count guard strictly asserts exact parity between manifest and active workspace tests. Counts re-verified this session (2026-11-07): default, all-features, and no-default-features all exit 0 with 503 passing.

## Recent Milestones Completed

1. **Runtime & CLI Integration of GNU Octave Execution Bridge (`crates/mlapp-runtime`, `crates/mlapp-host`, `crates/mlapp-cli`)**:
   - Integrated `mlapp-octave` as a first-class execution fallback for unsupported functions across App Designer runtime callbacks.
   - Added `AppRuntime::configure_bridges(allow_matlab: bool, allow_octave: bool)` with backward-compatible `configure_matlab_bridge`.
   - Added `allow_octave: bool` to `HostConfig` in `mlapp-host` and `--allow-octave` CLI flag in `mlapp-cli`.
   - Enhanced runtime error reporting: unsupported functions clearly suggest both `--allow-matlab` and `--allow-octave`.
   - Added unit and E2E host integration tests (`test_runtime_configure_bridges_octave_delegation`, `test_runtime_unsupported_function_hints_both_bridges`, and E2E UI mutation testing in `host_tests`).
   - Workspace test count grew from 349 to 351 tests (+2 net tests, 0 regressions).

2. **GNU Octave Subprocess Bridge (`crates/mlapp-octave`)**:
   - Clean-room out-of-process bridge communicating strictly over standard OS pipes (`stdin`/`stdout`/`stderr`) with `octave-cli`.
   - Atomic batch evaluation via `octave-cli --eval` with JSON response markers, avoiding pipe deadlocks.
   - Function-level safety allowlist denying hazardous system commands (`system`, `dos`, `delete`, `exit`, `fork`, etc.).
   - Full serialization/deserialization between `rustlab_math::Value` and JSON-lines IPC protocol.
   - Comprehensive test suite (8 tests) covering process lifecycle, mock execution, safety denials, protocol roundtrips, and differential oracle conformance when Octave is present.

2. **PyO3 Python Package (`matrust` / `crates/mlapp-py`)**:
   - Clean-room CPython extension module compiled with `abi3-py39` forward compatibility for Python 3.9+.
   - `Package` context manager for inspecting `.mlapp`/`.mlappinstall` archives, extracting components, and inspecting manifests.
   - `Session` interactive handle for evaluating scripts, dispatching UI events, and getting/setting component properties.
   - Custom typed exception hierarchy (`MlappError`, `PackageError`, `SessionError`).
   - Clean zero-warning error conversion pattern satisfying strict `-D warnings` without any `#[allow]`.
   - Complete Python package layout under `python/matrust` with PEP 484/561 type stubs (`__init__.pyi`), marker (`py.typed`), and unit test suite.
   - Tested and passing in CI across 6 platform/version combinations (Python 3.9 & 3.12 on Ubuntu, macOS, Windows).

3. **Desktop IDE Shell & Simulink Integration (`crates/matrust_studio`, `crates/mlapp-sim`)**:
   - Complete desktop IDE layout with multi-tab editor, workspace inspector, simulation canvas, and offline documentation browser.
   - Zero AI / Zero Copilot policy enforced across all source files and dependencies.
   - Acceptance test `T-ENTROPY` verified.
   - Simulink block diagram engine (`crates/mlapp-sim`) with discrete/continuous solvers and `.slx` inspection CLI (`slx-inspect`).

4. **CI Matrix & Security Hardening**:
   - 14/14 automated jobs on GitHub Actions:
     - Code Formatting (`cargo fmt --check`, cbindgen header validation)
     - MSRV Check (`cargo check` on Rust 1.88.0)
     - Security & License Checks (`cargo-deny`, `cargo-audit`, Zero-AI crate/symbol check)
     - Unsafe Code Audit (`cargo-geiger`)
     - Cargo Fuzz Targets (5 targets running 60s each in smoke run)
     - 6x Python Bindings matrix (Python 3.9 and 3.12 on Ubuntu, macOS, Windows)
     - 3x OS Build & Test matrix (Ubuntu, macOS, Windows) with Clippy, unit/integration tests, benchmarks, docs, and test count guard.

## Honest limitations

- **0 real `.mlapp` apps tested.** `MLAPP_REAL_APPS_DIR` is unset. The container opt-in test prints `SKIPPED: MLAPP_REAL_APPS_DIR unset (0 real apps tested).`
- **MATLAB Oracle:** A MATLAB R2025a tree exists at `C:\Program Files\MATLAB\R2025a`, but no runnable `matlab.exe` was found; `matlab -batch` cannot run without a host MATLAB binary. The fallback GNU Octave bridge serves as an active open-source differential oracle.
- **GUI Automation:** Native eframe window and automated `--autotest` headless engine are verified; physical Win32 mouse click simulation on remote headless runners remains guarded by synthetic event queues.
- **C ABI:** Header generation (`mlapp.h`), integer handles, null checks, and panic isolation are tested; no Miri/ASan fuzzing of raw pointers.

## Recent Milestones Completed

6. **B2.2 rustlab-plot: renderer-independent plot model + deterministic SVG** (`crates/rustlab-plot`, builtins in `rustlab-stdlib`):
   - New core crate `crates/rustlab-plot` with `Figure`, `Axes`, `Series` (Line/Scatter/Bar/Histogram), `Text`, `Legend`, `Scale`, and deterministic SVG renderer (`to_svg`) with fixed 2-decimal formatting and documented "nice ticks" rule.
   - Thread-local `PlotRegistry` mirrors MATLAB's `gcf`/`gca` within one interpreter session.
   - Builtins registered in `rustlab-stdlib`: `figure`, `plot`, `scatter`, `bar`, `hist`, `hold`, `subplot`, `xlabel`, `ylabel`, `title`, `legend`, `xlim`, `ylim`, `grid`, `saveas`.
   - Help entries, `docs/functions/*.md` for each builtin, `docs/builtins.txt` updated (240 entries).
   - Snapshot tests with byte-equal `.svg` reference files.
   - No GUI, no egui, no resvg; works under `--no-default-features`.

6. **GUI Polish S4: input-handling fixes** (`apps/desktop`):
   - Command Window no longer steals focus when buffer is empty
   - Command Window arrow keys scoped to focused input only
   - Completion popup arrow keys scoped to popup focus
   - Editor gutter rows use stable per-row ids
   - Fixed pre-existing B2.2 rustlab-stdlib compile errors (ishhold_fn,
     ok_or_else on Option, nice_step clippy lint)
   - Added 2 new regression tests; all 63 desktop tests pass

## Next steps

1. Keep CI strictly green on every push without loosening `-D warnings` or deleting tests.
2. Provide real `.mlapp` fixtures via `MLAPP_REAL_APPS_DIR` when available to test full third-party App Designer packages.
3. GUI polish S5 (layout fixes: toolstrip overflow, help panel clipping,
   figures empty state) is the next proposed step.
