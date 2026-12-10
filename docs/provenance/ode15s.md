# Provenance: `ode15s`

- **Group**: MG2
- **Behaviour sources**: Implicit Euler with modified Newton and finite-difference Jacobian (Hairer & Wanner, Solving ODEs II)
- **Oracle / verification**: None (verified via analytical / closed-form unit tests)
- **Test coverage**: `ode_suite_tests.rs` (`docs/functions/ode15s.md`)
- **Clean-room statement**: no Octave source was consulted.
