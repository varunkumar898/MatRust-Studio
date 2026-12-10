# Provenance: `deconv`

- **Group**: MG3
- **Behaviour sources**: Polynomial long division / inverse FIR filtering (Oppenheim & Schafer, Discrete-Time Signal Processing)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/deconv.log
- **Test coverage**: `signal_builtins_tests.rs` (`docs/functions/deconv.md`)
- **Clean-room statement**: no Octave source was consulted.
