# Provenance: `curl`

- **Group**: MG1
- **Behaviour sources**: 2D/3D curl via central/one-sided finite differences (public vector calculus definition)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/curl.log
- **Test coverage**: `calculus_builtins_tests.rs` (`docs/functions/curl.md`)
- **Clean-room statement**: no Octave source was consulted.
