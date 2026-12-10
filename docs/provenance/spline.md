# Provenance: `spline`

- **Group**: MG3
- **Behaviour sources**: Not-a-knot cubic spline interpolation with tridiagonal solve (de Boor, A Practical Guide to Splines)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/spline.log
- **Test coverage**: `signal_builtins_tests.rs` (`docs/functions/spline.md`)
- **Clean-room statement**: no Octave source was consulted.
