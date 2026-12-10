# Provenance: `pwelch`

- **Group**: MG3
- **Behaviour sources**: Welch averaged modified periodogram PSD estimate (Welch, 1967; Oppenheim & Schafer)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/pwelch.log
- **Test coverage**: `signal_builtins_tests.rs` (`docs/functions/pwelch.md`)
- **Clean-room statement**: no Octave source was consulted.
