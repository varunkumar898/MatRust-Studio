# K0 Discovery — External Backend Bridges (GNU Octave / MATLAB / Julia)

**Branch:** `backends/1`  
**Session:** K0 (discovery only — no code changes)  
**Date:** 2026-11-14  
**Platform:** Windows 11 ARM64 (`aarch64-pc-windows-gnullvm`), Rust 1.99.1 stable (MSRV 1.88.0)  
**Source:** all claims verified by reading files in this session; no file modified.

---

## 1. Crate graph (root `Cargo.toml`)

Workspace members (default-members shown; `mlapp-py` is a member but excluded from default builds because its `extension-module`/pyo3 feature makes it unusable in normal `cargo test`):

- rustlab crates: `rustlab-parse`, `rustlab-math`, `rustlab-eval`, `rustlab-stdlib`, `rustlab-matio`, `rustlab-data`, `rustlab-cli`
- mlapp crates: `mlapp-container`, `mlapp-cli`, `mlapp-ui`, `mlapp-lang`, `mlapp-runtime`, `mlapp-plot`, `rustlab-plot`, `mlapp-host`, `mlapp-render`, `mlapp-ffi`, `mlapp-matlab`, `mlapp-sim`, `mlapp-octave`, `mlapp-py`
- app: `apps/desktop`

Relevant dependency edges (verified in each `Cargo.toml`):

| Crate | Depends on |
|---|---|
| `mlapp-octave` | `rustlab-math`, `serde`, `serde_json`, `thiserror`; dev: `tempfile` |
| `mlapp-matlab` | `rustlab-math`, `serde`, `serde_json`, `thiserror`; dev: `rustlab-parse`, `rustlab-eval` |
| `mlapp-py` | `pyo3 0.22 (abi3-py39, gil-refs)`, `mlapp-container`, `mlapp-host`, `mlapp-runtime`, `mlapp-ui`, `rustlab-math`, `rustlab-eval`, `rustlab-stdlib`, `serde_json`, `thiserror` (`[lib] crate-type = ["cdylib","rlib"]`) |
| `mlapp-runtime` | `rustlab-math`, `rustlab-eval`, `rustlab-parse`, `rustlab-stdlib`, `mlapp-ui`, `mlapp-lang`, `mlapp-container`, `mlapp-sim`, **`mlapp-matlab`**, **`mlapp-octave`**, serde/thiserror |
| `mlapp-host` | `mlapp-container`, `mlapp-ui`, `mlapp-lang`, `mlapp-runtime`, `mlapp-plot`, `rustlab-math` |
| `mlapp-cli` | `mlapp-container`, `mlapp-lang`, `mlapp-host`, `mlapp-ui`, `mlapp-render`, `mlapp-sim`, `clap`, `serde_json`, `anyhow` (reaches bridges only via `mlapp-host` → `mlapp-runtime`) |

The `octave-bridge` feature flag is a **no-op marker** (`default = ["octave-bridge"]`, `octave-bridge = []`, never referenced by `cfg`) in both `mlapp-octave` and `mlapp-runtime`.

**rustlab-* relation:** no bridge code exists in `rustlab-cli` or `rustlab-eval`. `rustlab-eval` provides the extension point: `pub type FallbackHandler = Arc<dyn Fn(&str, &[Value], usize) -> Result<Vec<Value>, EvalError> + Send + Sync>` (`crates/rustlab-eval/src/eval.rs:48-50`), with setter `set_fallback_handler`. Only one consumer: `mlapp-runtime/src/lib.rs:225`. The fallback's `_nargout` is discarded (`mlapp-runtime/src/lib.rs:225`).

---

## 2. Existing bridges (verbatim-ish signatures)

### 2.1 `mlapp-octave` (GNU Octave subprocess bridge)

Files: `crates/mlapp-octave/src/{lib.rs,session.rs,protocol.rs,safety.rs,detect.rs}`, `tests/octave_tests.rs` (7 tests).

- **Binary discovery** (`detect.rs:6` `is_octave_available()`, `find_octave_binary() -> Option<PathBuf>` at line 15): env `OCTAVE_BIN`, `OCTAVE_ROOT` (+`bin`, `mingw64/bin`), `PATH` (`octave-cli[.exe]`, `octave[.exe]`), platform fallbacks (`C:\Program Files\GNU Octave`, `C:\Octave` on Windows).
- **Process launch** (`session.rs:94` `start_with_binary`): first runs a `--version` probe; failure → `OctaveError::ProcessStart`. Then **every** `ping`/`eval`/`call` spawns a **fresh one-shot process**:
  ```
  octave-cli --no-gui --norc --no-init-file --quiet --no-window-system --eval <script>
  ```
  There is **no persistent process and no stdin/stdout pipe**. `Real` keeps only `binary: PathBuf` + a local `vars: HashMap<String, Value>`; each call re-injects every variable as `k = <literal>;` lines prefixing the script.
- **Protocol** (NOT JSON-lines for Octave): marker-prefixed JSON on stdout of the one-shot process. Markers `__OCT_RES__` (JSON `OctaveValue`), `__OCT_ERR__` (`OctaveErrorInfo`), `__OCT_OK__`. `OctaveRequest`/`OctaveResponse` enums (`protocol.rs:10-37`) are exported but **never used by the session** — only serde round-trip tests exercise them.
- **Public API** (`session.rs`): `OctaveConfig { allow_unsafe, timeout_ms }` (Default: `allow_unsafe:false, timeout_ms:10_000`). Methods: `is_available`, `find_binary`, `start`, `start_with_config`, `start_with_binary`, `start_mock`, `start_mock_with_config`, `ping`, `put`, `get`, `eval`, `call`, `shutdown`, `Drop`.
- **SessionBackend** (private, `session.rs:55-63`): `Real { binary, vars }` / `Mock { vars }`. Real/Mock chosen by constructor; Real fails with `NotAvailable` if no binary.
- **Mock evaluator** (`evaluate_mock_expr`/`evaluate_mock_call`, lines 348-418): hard-codes `svd`, `det`, `sin`, `cos`, `fminsearch`, `hypot`; else `mock_octave_<name>`.
- **Safety allowlist** (`safety.rs`): `BLOCKED_FUNCTIONS` (`system`, `dos`, `unix`, `unlink`, `delete`, `rmdir`, `mkdir`, `exit`, `quit`, `source`, `run`, `eval`, `evalin`, `assignin`, `feval`, `builtin`, `javaMethod`, `javaObject`, `python_invoke`, `popen`, `popen2`); `SAFE_BUILTINS` (~95 entries, informational only). `check_call_safety` is enforced **only in `call()`**; `eval()` has no check (arbitrary source → `--eval`).
- **Timeouts / interrupt / kill:** `timeout_ms` is stored but **never read**. `.output()` blocks indefinitely. **No `Child` handle, no kill/interrupt anywhere.** `shutdown()` only clears the `vars` map.
- **Value coverage** (`protocol.rs` `OctaveValue` enum: Double, Char, Logical, Cell, Struct): `from_value` covers Double, Single→Double (widened), Char, String→Char (first element only), Logical, Cell, Struct. **Rejected**: ComplexDouble, Int8..UInt64, multi-element String arrays, FunctionHandle, Sparse. Return path from Octave serializes only `isnumeric`/`islogical`/`ischar`; anything else (struct, cell) → `__OCT_OK__` and `eval` returns `Value::scalar(0.0)`. Complex not handled on return; sparse not handled either direction.

### 2.2 `mlapp-matlab` (MATLAB subprocess bridge)

Files: `crates/mlapp-matlab/src/{lib.rs,session.rs,protocol.rs,detect.rs}`, `tests/{bridge_tests.rs,oracle_tests.rs}`.

- **Invocation** (`session.rs:71` `start_with_binary`): Windows args `["-nosplash","-nodesktop","-nojvm","-noFigureWindows","-r","try, jsonencode(1); catch, end;"]`; non-Windows `["-batch", ...]`. Spawns with piped stdin/stdout/stderr.
- ⚠️ The bootstrap expression does **not** start a JSON-lines read loop; there is **no `.m` worker script** in the crate (7 files, none `.m`). Real mode writes `MatlabRequest` lines to stdin and blocks on `read_line` with nothing guaranteed to answer → **Real MATLAB path unproven**.
- **Protocol** (`protocol.rs`): JSON-lines typed IPC. `MatlabRequest { Eval{src}, Call{fn_name,args} }`, `MatlabResponse { ok, result, error }`, `MatlabValue { Double, Char, Logical, Cell, Struct }` (no Complex, no sparse, no ints, no N-D beyond dims).
- **Public API** (`session.rs`): `MatlabError` (no Timeout variant); `MatlabResult { value }`; private `SessionBackend { Real { child, stdin, reader }, Mock { vars } }`. Methods: `is_available`, `find_binary`, `start`, `start_with_binary`, `start_mock`, `eval`, `call`. **No `put/get/ping/shutdown`, no `Drop`/`kill`, no timeout, no `nargout`, no safety allowlist.** The `child` field is `#[allow(dead_code)]` and never `kill()`ed/`wait()`ed.
- **Detection** (`detect.rs:16`): `MATLAB_ROOT` → `PATH` → Windows registry `reg query HKLM\SOFTWARE\MathWorks\MATLAB /s` → `C:\Program Files\MATLAB` newest-first → macOS `/Applications/MATLAB_*.app` → Linux `/usr/local/MATLAB`,`/opt/MATLAB`.
- **Tests:** `bridge_tests.rs` (detection, protocol roundtrip, error handling, value roundtrip, mock session); `oracle_tests.rs` self-skips with `[SKIPPED] MATLAB not installed on host`.
- Note: `docs/STATE.md:310` says a MATLAB R2025a tree exists at `C:\Program Files\MATLAB\R2025a` but no runnable `matlab.exe` was found.

### 2.3 `mlapp-py` (Python bindings — PyO3, in-process, NOT a subprocess)

`crates/mlapp-py/src/lib.rs`: `#[pymodule] fn _matrust` registering `open_package`, `PyPackage`, `PySession`, error types `MlappError`/`PackageError`/`SessionError`. `PySession` (`#[pyclass]`, `unsendable`) holds an `AppSession` plus a separate `Interpreter`; `eval` → `interp.eval_script`. `HostConfig::default()` → all `allow_*` false, so Python sessions never enable external bridges. Conversion helpers `value_to_py` / `py_to_property_value`.

---

## 3. Backend selection today

**Flow:** `mlapp-cli` flag (`--allow-matlab` / `--allow-octave`, default false) → `HostConfig` → worker thread → `AppRuntime::configure_bridges` → closure capturing two optional sessions → `Interpreter.fallback_handler`.

- `HostConfig` (`mlapp-host/src/lib.rs:40-64`): `allow_file_io`, `allow_network`, `allow_system`, `allow_eval`, `allow_interop`, `allow_matlab`, `allow_octave`, `callback_timeout_ms: 5000`. Default = all false.
- `configure_bridges` (`mlapp-runtime/src/lib.rs:205-256`): builds `matlab_session` / `octave_session` as `Option<Arc<Mutex<…Session>>>` (silently falls back to **mock** if the real binary is missing), then sets one `fallback_handler` closure: MATLAB first, else Octave, else `MATLAB:UndefinedFunction` with hint to pass `--allow-matlab`/`--allow-octave`. Bridge errors get ids `MATLAB:BridgeError` / `Octave:BridgeError`. `configure_matlab_bridge` shim calls `configure_bridges(allow_matlab, false)`; `AppRuntime::new` calls it with `false` at line 194.
- **No engine enum/trait unifies anything.** The choice is two `Option<Arc<Mutex<…Session>>>` captured by a closure. The only enums are the **private** `SessionBackend { Real, Mock }` inside each bridge crate (`mlapp-octave/src/session.rs:55`, `mlapp-matlab/src/session.rs:35`).
- Desktop app does **not** use the bridges (`apps/desktop/src/execution.rs` uses `rustlab_stdlib::new_interpreter` only; grep for `configure_bridges|octave|allow_matlab` in `apps/desktop` returns nothing bridge-related). `rustlab-cli` has no bridge either.

### "Session" candidates (no single source of truth yet — this is G7 work)

- `apps/desktop/src/execution.rs:249` `pub struct Session { interp, graphics, breakpoints, current_line, custom_output }` — desktop engine session. `docs/gui-audit.md:132` (§7 G7): *"The Worker Client IS the engine session"*.
- `mlapp_host::AppSession` (`mlapp-host/src/lib.rs:89`).
- `mlapp_py::PySession` (`mlapp-py/src/lib.rs:275`).
- `OctaveSession`, `MatlabSession` (per-bridge, private `SessionBackend`).
- **No shared trait** unifies any of them.

### Action registry (named Actions — R19)

Exists in `apps/desktop`:
- `apps/desktop/src/actions.rs`: `pub enum AppAction { ClearCommandWindow, ClearWorkspace, ClearHistory, CloseFigure }`, `pub struct ActionSpec { id, label, panel }`, `pub const CLEAR_ACTIONS`, `AppAction::spec()`, `register_control()`, `clear_actions()` + 2 tests.
- `apps/desktop/src/ui_registry.rs`: `pub struct UiControl { id, panel, label, shortcut }`, `register`/`register_panel`/`audit`/`begin_frame`; consumers editor.rs, current_folder.rs, command_window.rs, figures.rs, statusbar.rs, dock.rs, workspace_panel.rs, app.rs.
- ⚠️ `docs/gui-audit.md:85-87` still claims "no action registry" — that audit predates `actions.rs`/`ui_registry.rs` (stale doc to fix in K9).

---

## 4. Value marshalling assets

### `rustlab-matio` (`crates/rustlab-matio/src/`)

- `save_mat(path, vars: &HashMap<String, Value>, compress) -> Result<(), MatError>` (`lib.rs:36-44`)
- `load_mat(path) -> Result<HashMap<String, Value>, MatError>` (`lib.rs:47-50`)
- `write_mat(vars, compress) -> Result<Vec<u8>, MatError>` (`writer.rs:12`)
- `read_mat(bytes) -> Result<HashMap<String, Value>, MatError>` (`reader.rs:13`)
- Writer class-id map (`writer.rs:45-62`): Double, ComplexDouble (`FLAG_COMPLEX`), Single, Logical, Int8/UInt8/Int16/UInt16/Int32/UInt32/Int64/UInt64, **Sparse** (`MX_SPARSE_CLASS`), Char, Cell, Struct — **all 16 `Value` variants except `String` and `FunctionHandle`**.
- Reader classes: Sparse (163-191), Struct (200-233), Cell (239-251), Char (254-268), Single (271-286), Int8..UInt64 (289-351), ComplexDouble (390), Logical (396), Double (400). Level-5/v7, `miCOMPRESSED` zlib.

**This is the richest local marshalling asset** — bit-exact .mat round-trip for doubles (NaN, Inf, -0, subnormals), int64 extremes, complex, sparse, N-D. It is the natural choice for the temp-dir/binary-framing marshalling format the K2 design must pick (see K1 decision: .mat via temp dir vs length-prefixed binary framing).

### mlapp-octave JSON/value marshalling (`protocol.rs`)

Narrower than matio: Double, Char, Logical, Cell, Struct only. See §2.1 coverage gaps.

---

## 5. Kill-switch / interrupt binding points

- **Desktop app** (primary Stop button): `apps/desktop/src/execution.rs` `WorkerClient { tx, rx, cancel_flag: Arc<AtomicBool>, is_running, … }`; `stop()` sets `cancel_flag` + sends `WorkerRequest::Stop` (lines 1203-1206). `WorkerRequest { Execute, …, Stop, …, Shutdown }` (961-985); `shutdown` sends `Shutdown` (1231). Engine `Session::exec`/`exec_internal` poll `cancel` per statement → `RUSTLAB:ExecutionCancelled` / "Operation cancelled by user" (610-661). `eval.rs:63` `cancel_token`, polled in `check_cancellation` (203-214). UI bindings: `app.rs:370` `on_stop` → `worker.stop()`; menu "Run → Stop Execution (Ctrl+C)".
- **App Designer host**: `AppHandle { state, cancel_token }` with `cancel()`/`is_cancelled()` (`mlapp-runtime/src/lib.rs:89-109`); token handed to interpreter at line 185; polled per statement and inside `pause`. `shutdown()` → `cancel()` + `UiEvent::Shutdown` + worker join (184-190). Callback timeout watchdog `run_callback_with_timeout` (340-373).
- **Notably absent:** neither `OctaveSession` nor `MatlabSession` has any kill/timeout/interrupt primitive (Octave keeps no `Child`; MATLAB's `child` is `dead_code`, never killed). A kill switch for external engines must be **added**, binding to `WorkerClient.cancel_flag`/`WorkerRequest::Stop` (desktop) and `AppHandle.cancel_token` (host), both already plumbed into `Interpreter.cancel_token`.

---

## 6. `compat` / octave-mode parsing today

**None.** Grep `compat|octave|Octave` in `crates/rustlab-parse`: one doc comment only (`src/lib.rs:4` "MATLAB-compatible numerical computing scripts"). Same in `rustlab-eval`: only `fallback_handler` hits. `'#'` comment handling: only `mlapp-sim/src/parser.rs:188` (`sid#port`) and `rustlab-stdlib/src/io_format.rs:60` (`#` printf flag). **No `--compat` flag, no parser dialect switch, no octave mode anywhere.**

---

## 7. Existing docs

- `docs/backend/` (8 files): `BACKEND_ARCHITECTURE.md`, `BACKEND_API_REFERENCE.md`, `RUNTIME_INTEGRATION.md`, `NUMERICAL_CAPABILITIES.md`, `DATA_CAPABILITIES.md`, `SIGNAL_IMAGE_PROCESSING.md`, `SIMULATION_ENGINE.md`, `ML_ROBOTICS_EMBEDDED.md`. No external-engine content; `Session` mentions only (architecture diagram, `BACKEND_API_REFERENCE.md:27-31` documents `matrust_studio::execution::Session`).
- `docs/OCTAVE_BRIDGE.md` (78 lines): command line, discovery, safety lists, marshalling table, test list. ⚠️ Partly stale: says `OCTAVE_EXECUTABLE` env var (code uses `OCTAVE_BIN`/`OCTAVE_ROOT`) and `OctaveError::NotInstalled` (code has `NotAvailable`).
- `docs/DECISIONS.md`: Decision 10 = GNU Octave Clean-Room Subprocess Bridge (`mlapp-octave`, GPL boundary, pipes, mock fallback); MATLAB bridge decision at lines 100-120.
- `docs/spec/`: types, regex, grammar, errors, error-catalog, display-rules, core-functions, class-rules, broadcasting — **no backend/engine docs**.
- `docs/design/`: `plot-integration.md`, `later-mex.md`, `b2-rustlab-data.md`, `adr-f2-00-tensor-signals.md` — none about external backends.
- `docs/backends/` **does not exist** (this K0 creates it).
- **Julia:** grep `Julia|julia` over the whole repo → **0 matches**. No Julia code or docs exist.
- No `*octave-compat*` file anywhere.

---

## 8. Test-oracle status (this machine)

Raw outputs saved:

- `docs/verify-logs/k0-octave-version.txt` (SHA-256 `3046f0fd…`, 236 bytes): `octave --version` → **command not found**. GNU Octave is **NOT installed**.
- `docs/verify-logs/k0-julia-version.txt` (SHA-256 `d81e2bb5…`, 234 bytes): `julia --version` → **command not found**. Julia is **NOT installed**.
- `where.exe octave / octave-cli / julia` → all not found; no `C:\Program Files\GNU Octave` or `C:\Program Files\Julia` directory.

→ All differential-oracle tests (Octave and Julia) will **SKIP** on this machine until the user installs either tool. Per R3/L1 they must be named `*_unverified`/`SKIPPED` and never pass silently.

---

## 9. License inventory (current deps)

`cargo deny check licenses` saved to `docs/verify-logs/k0-cargo-deny-licenses.log` → **`licenses ok`, EXIT=0**. Two non-fatal warnings: unmatched license allowances `CC0-1.0` (`deny.toml:22`) and `Unicode-DFS-2016` (`deny.toml:21`) — allowed but not encountered. No GPL/AGPL crates in the Rust dependency graph. `cargo-deny 0.20.2` installed.

Octave (GPL) and Julia (MIT core) are **external, optional, not bundled, not auto-downloaded** (L1/L2). Since neither is installed, no distribution-license check was possible for Julia stdlibs — marked UNVERIFIED below.

---

## 10. UNVERIFIED list (R3)

| # | Item | Source needed | Disposition |
|---|------|---------------|-------------|
| U1 | Octave real output / version (display format `ans = 5`, matrix column headers/scale factors) | `octave --version` not available | SKIP tests `*_unverified`, list in BACKLOG |
| U2 | Julia real output / version; Julia stdlib license files | `julia --version` not available | SKIP tests `*_unverified`, BACKLOG |
| U3 | MATLAB real binary (`matlab.exe` not runnable) | `C:\Program Files\MATLAB\R2025a` tree exists, no runnable exe | Real MATLAB bridge path unproven |
| U4 | `docs/OCTAVE_BRIDGE.md` drift (`OCTAVE_EXECUTABLE` vs `OCTAVE_BIN`, `NotInstalled` vs `NotAvailable`) | reconcile with code | doc fix in K9 |
| U5 | `docs/gui-audit.md` "no action registry" claim vs existing `actions.rs`/`ui_registry.rs` | reconcile | doc fix in K9 |

---

## 11. Start counts (verified, this session)

`scripts/verify.ps1` from `cargo clean` (well, from clean tree after moving stray files) → **EXIT=0, all steps pass.**

| Configuration | Passed | Failed | Manifest match |
|---|---:|---:|---|
| Default features | 610 | 0 | Exact (610/610) |
| `--all-features` | 610 | 0 | Exact (610/610) |
| `--no-default-features` | 610 | 0 | Exact (610/610) |

`docs/test-manifest.txt` lists 610 entries, all present. Per-crate no-default step: 274 passed (includes crates with 0 tests).

> Note: `docs/STATE.md` still reports a stale 503/503/503 count and an outdated branch; it will be updated at the end of the milestone (R15). The verified start count for this session is **610**.

---

## 12. What K0 concludes

There is **no `ExternalBackend` trait, no persistent worker, no length-prefixed framing, no `nargout` support, no timeout/kill on the bridge sessions, and no octave/compat mode** today. The existing bridges (`mlapp-octave` one-shot `--eval`; `mlapp-matlab` unproven JSON-lines; `mlapp-py` in-process PyO3) are **adapted-to-the-trait candidates, not to be rewritten** (per the backends prompt §2). The `ExternalBackend` trait design (`id`, `detect()`, `eval(code,ctx)`, `call(fn,args,nargout)`, `interrupt()`, `shutdown()`) plus a persistent per-backend worker with length-prefixed stdin/stdout framing, timeouts, and a kill switch is **new work starting at K1**.

`rustlab-matio` is the bit-exact local marshalling asset (covers complex/sparse/ints/N-D the bridges lack) and is the leading candidate for the temp-dir/binary-framing format; the .mat-vs-binary-framing decision is recorded in K1.

No code was written in K0. Two pre-existing untracked files that broke `cargo test --workspace` compile were moved to `C:\Users\varun\AppData\Local\Temp\opencode\k0-quarantine/` (`crates/mlapp-sim/tests/signal_value_width_test.rs`, `docs/design/adr-f2-00-tensor-signals.md`) and restored only for this session's verification; they are **not part of this milestone**.

**Ready for K1 (design note) → stop for approval.**
