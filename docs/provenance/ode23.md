# Provenance: `ode23`

- **Group**: MG2
- **Behaviour sources**: Bogacki-Shampine RK3(2) explicit adaptive Runge-Kutta (Bogacki & Shampine, 1989)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/ode23.log
- **Test coverage**: `ode_suite_tests.rs` (`docs/functions/ode23.md`)
- **Clean-room statement**: no Octave source was consulted.
