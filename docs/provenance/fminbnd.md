# Provenance: `fminbnd`

- **Group**: MG4
- **Behaviour sources**: Golden-section + parabolic interpolation 1D bounded minimization (Brent, 1973)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/fminbnd.log
- **Test coverage**: `optimization_tests.rs` (`docs/functions/fminbnd.md`)
- **Clean-room statement**: no Octave source was consulted.
