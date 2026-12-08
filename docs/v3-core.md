# Version 3 — active reference core

The current dynamics are implemented in `escentron_core::theory_v3`. Both particles and all fields use a synchronous snapshot per step. See [the research record](../research/v3.0/README.md), [depletion](../research/v3.0/dynamic-hollow-saturation.md) and [orbital dynamics](../research/v3.0/orbital-dynamics.md).

Each simple Escentron must satisfy E0 = kg*m² + kl*p² + kk*|v|². The caller supplies one universal E0. Input and accepted states are checked against it (relative tolerance 1e-8 for floating-point accumulated drift); each accepted nonzero-response step also checks energy change within 128 machine epsilons. Nothing is renormalized during evolution. Complex particles are not implemented; their proposed energy is N*E0.

Gravity and levitation are summed separately. For source j, both fields vanish when r < beta*p_j/m_j; outside, the radial fields are proportional to -cg*m_j/r² and +cl*p_j/r³. The boundary uses the exterior field exactly at equality. Coincident centers are inside each positive cavity. beta is explicitly configured, not universal; research used 2e-5.

The target acceleration contributions are kwg*m*Fg and kwl*p*Fl. The projected shares are computed once from their resultant, with exact cancellation leaving the velocity and reservoirs unchanged. The coupled implicit midpoint update operates on the velocity component along that resultant and preserves the transverse component. It does not integrate reservoirs sequentially. There is no cross effect, artificial direct damping or velocity-history gate at rest.

A common response factor is reduced by bisection only if the full step violates the positive reservoir energy floor; the same factor applies to velocity, mass and pulse. No independent post-step clipping. The floor is specified in energy units: for a common mass/pulse floor 1e-5 and unit energy coefficients, use 1e-10. Time and position still advance over the full timestep.

## WASM migration

Version 3 changes the constructor parameter layout from 9 to 10 values:
`[kg, kl, kk, cg, cl, energy_floor, kwg, kwl, hollow_ratio, cosmic_energy]`.
Work coefficients are continuous-time response coefficients; the old reference_dt is removed. Particle and energy snapshot strides remain 8 and 4. All initial particles must already lie on the same E0 surface; invalid configurations are rejected. The deployed Alpha 7 website is not updated by this change.

## Scope

The midpoint identity is exact in real arithmetic for frozen coefficients. Moving hollow boundaries remain step-sampled, and the feasible-factor bisection has the same limitation as the experimental prototype (not a general first-boundary event solver). This is not a proof of physical validity, permanent capture, momentum conservation or natural damping. Alpha 7 source is [archived here](archive/alpha7/README.md).
