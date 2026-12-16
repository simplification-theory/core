# Reference implementation — 2.0 alpha.7

> Historical specification. For current definitions see [Principles of the Escentron](escentron-principles.md) and the [V3.1 solver](v3-core.md). Version-specific terminology below belongs to this earlier model.

The current API is `escentron_core::theory_alpha7`. The historical `theory_v2` API remains unchanged (alpha.6). Older root-level APIs are historical too and must not be used by new experiments.

- Quadratic reservoir energies: Eg = kg*m²; El = kl*p²; Ek = kk*|v|².
- Direct raw work: Wg = kwg*m*Fg; Wl = kwl*p*Fl, with independent fixed coefficients at reference_dt. Scale both by dt/reference_dt.
- J = kk*|v|*v; J' = J + applied Wg + applied Wl.
- Recover velocity from J'; allocate the signed kinetic energy change using the clamped projection of gravitational work onto total work. The complementary share belongs to levitational work. Exact cancellation means zero transfers.
- Reduce both work vectors by a common factor if the proposed reservoir depletion violates a positive floor; recompute the full exchange.
- Recover mass and pulse from the updated quadratic energies.

The existing trapezoidal position integration and common old-state snapshot are provisional numerical conventions, not new physical postulates. No artificial collision or rebound is introduced. Coefficients in tests are numerical fixtures, not calibrated constants.

Run `cargo test -p escentron-core --test theory_alpha7` and `cargo test --workspace`. No physical acceptance result is claimed by this implementation.
