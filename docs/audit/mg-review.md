# MG1–MG5 Code & Clean-Room Review (`docs/audit/mg-review.md`)

**Task**: Q7 (Provenance Backfill + MG-REVIEW)  
**Scope**: Clean-room origin check and edge-case audit for `ode15s`, `linprog`, `fminunc`, and quadrature (`integral`, `quad`, `quadgk`, `integral2`, `integral3`). No code was modified or copied during this review; findings are flagged below for owner review.

---

## 1. Clean-Room Origin Check

| Component | Location | Algorithm Observed | Clean-Room Verdict |
| :--- | :--- | :--- | :--- |
| `ode15s_fn` | `crates/rustlab-stdlib/src/solvers.rs` | Fixed-order implicit Euler + modified Newton with finite-difference Jacobian | **Clean**: standard textbook method; no resemblance to GNU Octave or proprietary code. |
| `linprog_fn` | `crates/rustlab-stdlib/src/optim.rs` | Two-Phase Simplex tableau with slack/artificial variables | **Clean**: standard textbook formulation; no resemblance to GNU Octave or proprietary code. |
| `fminunc_fn` | `crates/rustlab-stdlib/src/optim.rs` | BFGS quasi-Newton with Armijo backtracking and central-difference gradient | **Clean**: standard Nocedal & Wright formulation; no resemblance to GNU Octave or proprietary code. |
| Quadrature (`integral`, `quad`, `quadgk`, `integral2`, `integral3`) | `crates/rustlab-stdlib/src/solvers.rs` | Recursive adaptive Simpson's rule (`adaptive_simpson`, max depth 40) | **Clean**: standard textbook adaptive Simpson's rule; no resemblance to GNU Octave or QUADPACK. |

---

## 2. Edge Cases Flagged for Owner Review

1. **`ode15s_fn` (`crates/rustlab-stdlib/src/solvers.rs:496`)**:
   - Uses fixed-order implicit Euler (order 1) rather than variable-order NDF/BDF (orders 1–5), so stiff problems requiring high-order accuracy may take more steps or hit `max_steps = 100_000`.
   - `tspan` with more than 2 elements only uses `tspan[0]` and `tspan.last()`, rather than interpolating output at the requested intermediate `tspan` points.
2. **`linprog_fn` (`crates/rustlab-stdlib/src/optim.rs:900`)**:
   - Assumes column-major `a_ineq[j * m_ineq + i]` without validating `a_ineq.len() == m_ineq * n_vars`.
   - Upper-bound rows (`u[j] - lb_j`) do not handle `rhs < 0.0` (when `ub[j] < lb[j]`, should fail as infeasible) or `ub[j] = Inf`.
   - Omitted/empty `lb` defaults to `0.0` rather than `-Inf`.
3. **`fminunc_fn` (`crates/rustlab-stdlib/src/optim.rs:367`)**:
   - Uses Armijo backtracking only (no Wolfe curvature check), so a BFGS update can see `y^T s <= 0` unless explicitly guarded.
4. **Quadrature (`adaptive_simpson` / `integrate_1d_adaptive`, `crates/rustlab-stdlib/src/solvers.rs:1076-1264`)**:
   - `integral`, `quad`, and `quadgk` all route to `adaptive_simpson` (max depth 40) rather than Gauss-Kronrod for `quadgk`/`integral`.
   - Infinite integration bounds (`-Inf`, `Inf`) are not transformed or rejected before evaluating `f(a)` / `f(b)`.
