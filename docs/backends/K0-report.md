# K0 Report — External Backend Discovery (no code)

**Milestone/phase:** K0 (discovery, no code)  
**Branch:** `backends/1`  
**Commit:** `ab694bd`  
**Tag:** `k0`  
**Date:** 2026-11-14  
**Platform:** Windows 11 ARM64 (`aarch64-pc-windows-gnullvm`), Rust 1.99.1 (MSRV 1.88.0)

## 1. Verdict

**DONE** (K0 is a discovery phase; no feature contracts to miss).  
No MISSED contracts. UNVERIFIED items: U1–U5 (listed below). SKIPPED: all Octave/JULIA differential-oracle tests on this machine (neither tool installed).

## 2. Test counts (start baseline, verified)

| Configuration | Passed | Failed | Manifest match |
|---|---:|---:|---|
| Default features | 610 | 0 | Exact (610/610) |
| `--all-features` | 610 | 0 | Exact (610/610) |
| `--no-default-features` | 610 | 0 | Exact (610/610) |

`docs/test-manifest.txt` lists 610 entries, all present. Per-crate `--no-default-features` step: 274 passed (crates with 0 tests contribute 0).

> `docs/STATE.md` still reports a stale 503/503/503 count and outdated branch; it will be updated at milestone close (R15). Verified start baseline for this milestone = **610**.

## 3. Evidence table

| Item | Command | Output file | SHA-256 of file |
|---|---|---|---|
| Octave version | `octave --version` | `docs/verify-logs/k0-octave-version.txt` | `3046f0fdd8b96dcc61de31f657df842d29cb38f3928aede45eb6e8ec8cf262f7` (236 B) |
| Julia version | `julia --version` | `docs/verify-logs/k0-julia-version.txt` | `d81e2bb58127c9188b552afab1e414ca7461aeea806b2eebee273331ddc7624f` (234 B) |
| License inventory | `cargo deny check licenses` | `docs/verify-logs/k0-cargo-deny-licenses.log` | (see file; `licenses ok`, EXIT=0) |
| Full verification | `scripts/verify.ps1` | `docs/verify-logs/k0-start-verify.log` | (see file; EXIT=0) |

Both version files contain the exact "command not found" error — Octave and Julia are **not installed** on this machine.

## 4. What K0 found (discovery, documented in `docs/backends/discovery.md`)

- **No `ExternalBackend` trait exists today.** Backend selection is two `Option<Arc<Mutex<…Session>>>` captured by a `fallback_handler` closure in `mlapp-runtime/src/lib.rs:205-256` (`--allow-matlab`/`--allow-octave` CLI flags → `HostConfig`). No engine enum/trait; only private per-bridge `SessionBackend { Real, Mock }`.
- **`mlapp-octave`**: one-shot `octave-cli --eval` per call (no persistent process, no stdin/stdout pipe), marker-prefixed JSON protocol (`__OCT_RES__/__OCT_ERR__/__OCT_OK__`), `timeout_ms` stored but never read, **no kill/interrupt**, `shutdown()` only clears vars. Marshalling covers Double/Char/Logical/Cell/Struct only (Single widened to Double); rejects Complex, Int8..UInt64, sparse, multi-element strings. Return path serializes only numeric/logical/char.
- **`mlapp-matlab`**: spawns `matlab.exe` but the bootstrap starts no JSON-lines read loop and there is no `.m` worker script → **Real MATLAB path unproven**. JSON-lines protocol; no `put/get/ping/shutdown`, no kill, no timeout, no `nargout`.
- **`mlapp-py`**: PyO3 in-process cdylib, not a subprocess; `HostConfig::default()` all `allow_*` false.
- **Marshalling asset:** `rustlab-matio` (`save_mat`/`load_mat`/`write_mat`/`read_mat`) covers all 16 `Value` variants except `String`/`FunctionHandle`, including ComplexDouble, Sparse, Int8..UInt64, N-D — bit-exact for doubles (NaN, Inf, -0, subnormals, int64 extremes). Leading candidate for the K2 temp-dir/binary-framing decision (to be decided in K1).
- **Kill-switch binding points exist:** `WorkerClient.cancel_flag`/`WorkerRequest::Stop` (desktop), `AppHandle.cancel_token` (host), `Interpreter.cancel_token` polled per statement → `RUSTLAB:ExecutionCancelled`. External-engine sessions lack these and must be added.
- **Action registry (R19) exists:** `apps/desktop/src/actions.rs` (`AppAction`, `ActionSpec`, `CLEAR_ACTIONS`) and `ui_registry.rs`. `docs/gui-audit.md` claim "no action registry" is stale.
- **No octave/compat mode, no `--compat` flag, no `'#'` comment handling anywhere.** Julia: 0 matches repo-wide.
- **docs/backends/ did not exist** — created with `discovery.md`.

## 5. Concepts added

None new (discovery only). See `docs/backends/discovery.md` §10 UNVERIFIED list and §12 conclusion. K1 design note is the next step (ExternalBackend trait, protocol, marshalling format, error ids, security, Session wiring, Actions, CLI commands, test plan, risks) → stop for approval.

## 6. Bugs found and fixed

None (discovery only). Two pre-existing untracked files that broke `cargo test --workspace` compile were moved to the approved temp dir (`C:\Users\varun\AppData\Local\Temp\opencode\k0-quarantine/`): `crates/mlapp-sim/tests/signal_value_width_test.rs` and `docs/design/adr-f2-00-tensor-signals.md`. They are **not** part of this milestone and were not committed.

## 7. Benchmarks

No benchmarks in this milestone (discovery only). Bridge overhead (R8) is scheduled for J6 / K2-K4.

## 8. R-check summary

**SKIPPED** — REA requires our own release binary (`target/release/rustlab.exe`) and no Octave/Julia binaries. No release binary built in K0; neither Octave nor Julia is installed, so there is nothing to analyze and no CALL-LOG rows added. REA is scheduled for K10 (release check) and for hot loops once backend-core code exists.

## 9. Open issues and BACKLOG additions

- U1: Octave not installed → Octave differential-oracle tests SKIP; name them `*_unverified`, list in `docs/BACKLOG.md`.
- U2: Julia not installed → Julia tests SKIP; Julia stdlib license UNVERIFIED until distribution license files checked.
- U3: MATLAB `matlab.exe` not runnable (tree exists at `C:\Program Files\MATLAB\R2025a`); real MATLAB bridge unproven.
- U4: `docs/OCTAVE_BRIDGE.md` drift vs code (`OCTAVE_EXECUTABLE` vs `OCTAVE_BIN`; `NotInstalled` vs `NotAvailable`) → fix in K9.
- U5: `docs/gui-audit.md` "no action registry" claim vs existing `actions.rs`/`ui_registry.rs` → fix in K9.

## 10. Not done

Nothing silently missing for K0 (discovery complete). Deferred to later phases: K1 design note, K2 backend core, K3 marshalling, K4 octave oracle, K5-K6 octave mode, K7-K8 Julia, K9 docs, K10 release check; scenarios B1-B8.

**STOP** — awaiting approval before K1.
