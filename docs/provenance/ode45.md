# Provenance: `ode45`

- **Group**: MG2
- **Behaviour sources**: Dormand-Prince RK5(4) explicit adaptive Runge-Kutta (Hairer, Norsett & Wanner, Solving ODEs I)
- **Oracle / verification**: Black-box CLI oracle log recorded in docs/verify-logs/functions/ode45.log
- **Test coverage**: `ode_suite_tests.rs` (`docs/functions/ode45.md`)
- **Clean-room statement**: no Octave source was consulted.
