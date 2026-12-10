# Provenance: `quadgk`

- **Group**: MG1
- **Behaviour sources**: Adaptive quadrature (Quarteroni et al., 2007; Gauss-Kronrod signature)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/quadgk.log
- **Test coverage**: `calculus_builtins_tests.rs` (`docs/functions/quadgk.md`)
- **Clean-room statement**: no Octave source was consulted.
