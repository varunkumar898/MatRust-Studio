# Provenance: `fminunc`

- **Group**: MG4
- **Behaviour sources**: BFGS quasi-Newton with Armijo backtracking and central-difference gradient (Nocedal & Wright, Numerical Optimization)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/fminunc.log
- **Test coverage**: `optimization_tests.rs` (`docs/functions/fminunc.md`)
- **Clean-room statement**: no Octave source was consulted.
