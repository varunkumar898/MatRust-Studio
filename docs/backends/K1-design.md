# K1 Design Note — External Backend Bridges (GNU Octave / Julia)

**Branch:** `backends/1`  
**Phase:** K1 (design note only — no code yet)  
**Date:** 2026-11-14  
**Status:** STOP FOR APPROVAL before K2  
**Source:** K0 discovery (`docs/backends/discovery.md`), all claims verified against the repo this session.

---

## 1. What exists today (from K0)

- No `ExternalBackend` trait. Backend selection = two `Option<Arc<Mutex<…Session>>>` in a `fallback_handler` closure (`mlapp-runtime/src/lib.rs:205-256`), CLI flags `--allow-matlab`/`--allow-octave` (default false). No engine enum/trait; only private per-bridge `SessionBackend { Real, Mock }`.
- `mlapp-octave`: one-shot `octave-cli --eval` per call; **no persistent process, no stdin/stdout pipe**, `timeout_ms` stored but never read, **no kill/interrupt**, `shutdown()` only clears vars. Marshalling covers Double/Char/Logical/Cell/Struct only (Single→Double widened); rejects Complex, Int8..UInt64, sparse, multi-element strings. Return path serializes only numeric/logical/char.
- `mlapp-matlab`: spawns `matlab.exe` but no JSON-lines read loop / no `.m` worker → **real path unproven**. JSON-lines protocol; no kill/timeout/`nargout`.
- `mlapp-py`: PyO3 in-process cdylib, not a subprocess; not in scope for K1-K4 (Julia/Octave focus).
- **Marshalling asset:** `rustlab-matio` (`save_mat`/`load_mat`/`write_mat`/`read_mat`) covers all 16 `Value` variants except `String`/`FunctionHandle`, incl. ComplexDouble, Sparse, Int8..UInt64, N-D — **bit-exact for doubles** (NaN, Inf, -0, subnormals, int64 extremes). Level-5/v7, zlib compression.
- **Kill-switch binding points exist:** `WorkerClient.cancel_flag`/`WorkerRequest::Stop` (desktop), `AppHandle.cancel_token` (host), `Interpreter.cancel_token` polled per statement → `RUSTLAB:ExecutionCancelled`. External-engine sessions lack these.
- **Action registry (R19) exists:** `apps/desktop/src/actions.rs` (`AppAction`, `ActionSpec`, `CLEAR_ACTIONS`), `ui_registry.rs` (`UiControl`, `register_control`).
- **No octave/compat mode, no `--compat`, no `'#'` comment handling.** Julia: 0 repo matches. Octave and Julia **not installed** on this machine → all oracle/differential tests SKIP here.

---

## 2. Scope (K1 is design only)

IN:
- `ExternalBackend` trait definition and semantics
- Persistent worker-process model per backend (not one process per call)
- Length-prefixed stdin/stdout framing protocol, timeouts, kill switch
- Marshalling format decision and justification (.mat temp dir vs binary framing)
- Error id scheme (`MATLAB:` vs `Octave:` vs `RUSTLAB:` vs `Julia:` prefix)
- Security rules (no shell string concatenation, args as arrays, per-session temp dir cleaned on exit, no network)
- Session wiring (single source of truth, G7)
- Named Actions + CLI commands
- Test plan (mock-backed so tests run without Octave/Julia)
- Risks

OUT (later phases):
- Code (K2+)
- Octave/JULIA native mode parser items O1-O5 (K5-K6)
- Julia worker startup script (K7)
- Differential oracle harness (K4/K5-J5)
- Docs/LEARNING (K9)

---

## 3. Design decisions

### D1 — Trait: `ExternalBackend` (new crate or mlapp-backend?)

**Decision:** Put the trait + worker + framing in a **new workspace crate `mlapp-backend`** (justification: keeps `mlapp-octave`/`mlapp-matlab` unmodified as adapters; core crates never depend on plotting/ML/hardware per AGENTS.md §2.2; new crate = MIT/Apache/BSD justified, see D9). `mlapp-octave` and a new `mlapp-julia` adapter implement the trait; existing bridges are **adapted, not rewritten**.

```rust
pub struct BackendInfo { pub path: PathBuf, pub version: String }
pub struct BackendOutput { pub stdout: String, pub stderr: String, pub values: Vec<Value> }

pub trait ExternalBackend: Send + Sync {
    fn id(&self) -> &str;                       // "octave" | "julia" | "matlab"
    fn detect(&self) -> Option<BackendInfo>;    // resolve binary + version
    fn eval(&mut self, code: &str, ctx: &EvalCtx) -> Result<BackendOutput, BackendError>;
    fn call(&mut self, fn_name: &str, args: Vec<Value>, nargout: usize) -> Result<Vec<Value>, BackendError>;
    fn interrupt(&mut self) -> Result<(), BackendError>;   // kill-switch bound to Stop
    fn shutdown(&mut self) -> Result<(), BackendError>;
}
```

`EvalCtx` carries `nargout`, working dir, temp dir, cancel token. `BackendError` carries an id and message; ids use the mode column (AGENTS.md R12 / backends prompt O10): `Octave:<id>`, `Julia:<id>`, `RUSTLAB:<id>` for bridge-internal failures.

### D2 — Persistent worker per backend (not one process per call)

**Decision:** One long-lived `Child` per backend instance, communicating over piped stdin/stdout. The K0 finding that `mlapp-octave` spawns one process per call is exactly what K2 replaces. Crash of the worker never crashes the app: each call wraps in `match child.wait_timeout` / on write error → `BackendError::WorkerCrashed`, caller may `restart()`.

### D3 — Framing: length-prefixed messages over stdin/stdout

**Decision:** Binary framing, length-prefixed:
```
[4-byte little-endian u32 payload length][payload bytes]
```
Payload = JSON (serde_json) envelope:
```json
{"kind":"request|response","id":"<uuid>","op":"eval|call|interrupt|shutdown|ping",
 "code": "...", "fn": "...", "args": [...], "nargout": N,
 "ok": true|false, "result": [...], "error": {"id": "...", "message": "..."}}
```
Rationale: length prefix prevents stream desync; one message per call/response; easy to scan for malformed frames without panicking (protocol fuzz in K2). JSON keeps it human-debuggable; binary framing avoids shell-escaping entirely.

### D4 — Marshalling format: `.mat` via per-session temp dir (CHOSEN) vs binary framing

**Decision: `.mat` via a per-session temp directory, using `rustlab-matio` (`write_mat`/`read_mat`).**

Justification (verified in K0):
- `rustlab-matio` already covers all 16 `Value` variants except `String`/`FunctionHandle`, including ComplexDouble, Sparse, Int8..UInt64, N-D — exactly the classes the bridges lack.
- Bit-exact round-trip for doubles (NaN, Inf, -0, subnormals, int64 extremes) is required by the prompt; matio is the existing tested asset for this.
- Reuses tested code; no new binary format to specify, implement, and test.
- Temp dir is per-session, created on session start, cleaned on exit (security). Files named with a session+call nonce, never user-controlled names.
- Binary framing (raw memory) was considered and rejected: endianness, NaN-boxing, and class-tag layout would need a fresh spec and are not bit-exact across toolchains by default.

**Trade-off accepted:** process spawn + file I/O per call is slower than pure socket framing; acceptable for phase 1; performance measured in J6/K2-K4, optimized later only if contract missed.

Round-trip requirement: bit-exact for doubles tested with NaN, Inf, -0, subnormals, int64 extremes (K3).

### D5 — Error ids (R12 / O10)

| Prefix | Owner | Example |
|---|---|---|
| `MATLAB:` | MATLAB-documented ids | `MATLAB:UndefinedFunction` (existing) |
| `Octave:` | Octave-documented ids | `Octave:InvalidFunction` |
| `Julia:` | Julia-reported message id | `Julia:UndefVarError` |
| `RUSTLAB:` | RustLab-only | `RUSTLAB:WorkerCrashed`, `RUSTLAB:ExecutionCancelled`, `RUSTLAB:MarshallingError` |

Every id, message, warning lives in `docs/spec/error-catalog.md` with a source or UNVERIFIED (R12). Catalog gets a `mode` column (matlab/octave/julia/default) per O10.

### D6 — Security

- **No shell string concatenation:** code/args passed as arrays to `Command`, never via a shell string. The worker startup script and request framing carry code as data, not as command-line text.
- **Temp files in per-session temp dir:** created at session start, cleaned on `shutdown()`/drop; nonce-named so two sessions never collide; never in the user's working tree.
- **No network:** backend code never opens sockets; Octave/Julia are local subprocesses found by path/PATH only (L1/L2). Static check in B7 proves no network crates in backend code.
- **Safety allowlist:** `mlapp-octave`'s `check_call_safety` is kept for `call()`; extended to `eval()` in the adapter so arbitrary `--eval` source is also screened (K0 found `eval()` had no check).

### D7 — Session wiring (single source of truth, G7)

**Decision:** Backend selection lives in the engine `Session` (desktop `apps/desktop/src/execution.rs:249` `Session`, or a new engine Session type). Fields:
- `active_language: Language` (matlab | octave | julia)
- `backend_paths: HashMap<Language, Option<PathBuf>>`
- `backend_worker: Option<Box<dyn ExternalBackend>>`
- `temp_dir: TempDir` (per-session, cleaned on exit)

Panels only render; they never start workers or choose backends. All changes go through named Actions (D8).

### D8 — Actions + CLI (R19)

Everything is a named Action reachable from the CLI. New actions:
- `backend-select` (language + path)
- `backend-detect` (report version / not found)
- `backend-interrupt` (kill switch)
- `backend-restart` (after crash)
- `octave-compat` (toggle mode — K5+)
- `rustlab test <file.m>` (own test runner — O7)

Added to `apps/desktop/src/actions.rs` `AppAction` enum + `CLEAR_ACTIONS`/`ActionSpec`, and exposed via `mlapp-cli` subcommands (`mlapp-cli backend ...`, `mlab-cli test ...`). CLI already parses `--allow-matlab`/`--allow-octave`; extended with `--compat octave|matlab` and backend subcommands.

### D9 — New crate justification (R10)

New crate `mlapp-backend`:
- Justification: unified trait/worker/framing shared by Octave and Julia adapters; keeps `mlapp-octave`/`mlapp-matlab` unmodified.
- Version: `0.1.0` (workspace versioning).
- License: MIT or Apache-2.0 (matches workspace; verified via `cargo deny`).
- Maintenance: in-repo, maintained by this project.
- Dependency additions: none beyond workspace crates + `serde_json` + `uuid` (uuid already in lockfile? verify in K2; if new, run `cargo deny check licenses`).

`--no-default-features` must still build and pass tests (R13): the trait and mock backend compile with no features; Octave/Julia adapters are feature-gated behind `octave-bridge`/`julia-bridge` (real flags, not no-op markers like today).

---

## 4. Test plan (mock-backed; runs without Octave/Julia)

All in `mlapp-backend`, all three feature configs (default / all-features / no-default):

1. **Protocol fuzz:** malformed frames (bad length, truncated payload, invalid JSON, unknown op) never panic; return `BackendError::Protocol`.
2. **Timeout:** worker that sleeps past deadline → `BackendError::Timeout`; call returns, app alive.
3. **Kill on Stop:** `interrupt()` → worker terminated; next call works after restart.
4. **Restart after crash:** kill child mid-call → `WorkerCrashed`; `restart()` yields a healthy worker.
5. **64 MB payload:** round trip of a 64 MB double array through the mock worker without OOM or frame desync.
6. **Mock backend:** a tiny Rust test binary speaking the protocol (implements eval/call with canned results), so every test runs without Octave or Julia.

Tests must exceed start counts (610); mock-based tests run in all three feature configs (R: "must exceed start").

---

## 5. Risks

| Risk | Mitigation |
|---|---|
| `mlapp-octave` real path has no kill/timeout (K0) | K2 replaces one-shot calls with persistent worker + `Child` handle; kill via `interrupt()`. |
| Octave/Julia not installed on this machine | All oracle/differential tests SKIP (counted, named `*_unverified`); mock covers 100% of trait logic. |
| `--no-default-features` semantics drift (R13) | Feature flags are additive only; mock/trait compile with no features; verify.ps1 step 8 enforces. |
| `cargo deny` new crate license | New crate MIT/Apache-2.0; run `cargo deny check licenses` in K2 and save output. |
| Temp dir left on crash | `TempDir` cleaned in `Drop`; session exit path cleans even on panic. |
| Workspace test-count guard (exact manifest parity) | New tests added to `docs/test-manifest.txt` in same commit; verify.ps1 step 9 enforces. |

---

## 6. Deliverables for K1 (this session)

- `docs/backends/K1-design.md` (this file)
- `docs/backends/discovery.md` already written (K0)
- No code changes
- Tag `k1`, STOP for approval before K2

**No code was written in K1.** Awaiting approval to start K2 (backend core: trait, worker management, framing, timeouts, kill, crash recovery, mock backend).
