# Escentron 3.1-alpha.1

This alpha preserves the V3 acceleration law, the clipped projection that assigns reservoir shares, the positive floor and the hollow convention. It changes how a finite step samples the state and the fields. The [3.0 baseline](https://github.com/nimamin/simplification-theory-core/tree/32c19c4d0858351393a3ad2538dc9399553a9f33) sampled fields and projected coefficients at the start of the step. On a radial approach this sampled the weaker end of an interval, then the stronger end on departure.

## Relation to the principles

The [Escentron principles](escentron-principles.md) define potential energy as $E_p=E_g+E_\ell$ and signed net work as $W=\Delta K=-\Delta E_p$. Both channels pass through the kinetic reservoir. The controller integrates mass, pulse and velocity with feedback. Position integrates velocity along a locally open path. The next field evaluation uses the updated geometry.

One accepted interval $h$ advances both the internal response and position. The common limiter scales the velocity response, while position still integrates over the full $h$. A solver iteration advances neither clock nor position independently. This numerical interval is adjustable. The physical origin of its duration remains open.

## Decisions carried forward

- Use the same response for approach, braking, rest and departure. No direction-dependent gain, history flag, smoothing near zero speed or imposed reflection.
- Add the incident gravitational fields together and the incident levitational fields together before computing the two responses. Exact cancellation gives zero instantaneous response.
- Keep the V3 projection and the single coupled floor constraint. Compute all changes from the same initial state. Only the converged endpoint becomes the next state.
- Treat reflection as a test of the symmetric model. It does not require a separate braking rule. Revisit this assumption if a reproducible observation distinguishes the two directions under matched conditions. Numerical drift alone does not establish such an effect.

## State and transfer

For each simple Escentron the caller supplies the common cosmic energy

$$
E_0=k_g m^2+k_\ell p^2+k_k\|\mathbf v\|^2.
$$

Both reservoir energies must remain at or above the specified positive floor. The hollow of source $j$ has radius $R_j=\beta p_j/m_j$. Both emitted fields vanish for $r<R_j$. At equality use the exterior fields. All coefficients are configured in model units.

Bars denote arithmetic endpoint means for state variables. Let $\mathbf G,\mathbf L$ be the two incident fields for the step. The V3 response and gravitational share are

$$
\mathbf a_g=k_{wg}\bar m\mathbf G,\quad
\mathbf a_\ell=k_{w\ell}\bar p\mathbf L,\quad
\mathbf a=\mathbf a_g+\mathbf a_\ell,\quad
\eta=\operatorname{clip}_{[0,1]}\frac{\mathbf a_g\cdot\mathbf a}{\|\mathbf a\|^2}.
$$

For nonzero resultant the levitational share is $1-\eta$. For a zero resultant both transfers vanish and the velocity stays constant. With step duration $h$ and the common floor factor $\alpha$, the converged equations are

$$
\Delta\mathbf x=h\bar{\mathbf v},\qquad
\Delta\mathbf v=h\alpha\mathbf a,\qquad
\Delta K=2k_k\bar{\mathbf v}\cdot\Delta\mathbf v,
$$

$$
2k_g\bar m\Delta m=-\eta\Delta K,\qquad
2k_\ell\bar p\Delta p=-(1-\eta)\Delta K.
$$

The energy differences sum to zero. At a smooth turning point the instantaneous transfer can vanish with nonzero acceleration. The coupled solve passes through zero velocity without a special change of law. With the floor inactive, exchanging endpoints and negating both velocities leaves these equations invariant. This property concerns a reversed trajectory under reversed conditions. It does not require every moving two-body encounter to return to its initial speed.

## Sampling the path

For each source use endpoint displacements $\mathbf d_0,\mathbf d_1$ from source to receiver and radii $r_i=\|\mathbf d_i\|$. On a smooth exterior interval use

$$
\mathbf n_d=\frac{\mathbf d_0+\mathbf d_1}{r_0+r_1},\quad
\mathbf G_j=-c_g\bar m_j\frac{\mathbf n_d}{r_0 r_1},\qquad
\mathbf L_j=c_\ell\bar p_j\frac{r_0+r_1}{2r_0^2r_1^2}\mathbf n_d.
$$

For a fixed source and straight radial travel these factors are the exact spatial means. For oblique motion the direction is a symmetric approximation satisfying $\mathbf n_d\cdot(\mathbf d_1-\mathbf d_0)=r_1-r_0$. An interval that could touch the midpoint hollow uses a midpoint sample, including the zero-field interior. This approximation does not locate a moving boundary crossing. Reduce the step near a hollow.

## Numerical acceptance

Every iteration reads a common snapshot of candidate endpoints. It evaluates source fields, direction, shares and the coupled midpoint solve again from the original state. Individual iterations do not advance time. The existing common factor remains one unless the candidate would violate a floor. In that case the same factor limits all coupled increments by bisection. The floor can block a withdrawal while permitting a deposit. No reservoir is clipped separately. Exact reversal is not guaranteed across an active floor.

The iteration stops when every component changes by at most 16 machine epsilons times the larger of one and the two component magnitudes. After 48 unsuccessful iterations the call reports NoConvergence. Retry from the original state with a smaller step. In Rust, discard output scratch buffers on error. Browser batches roll back. Per-state validation uses relative tolerance 1e-8 for the initial energy relation and checks nonzero-response energy drift against 128 machine epsilons times the incoming energy. No renormalization is applied.

## Regression record

Run the following from the repository root.

    cargo test --workspace
    cargo test -p escentron-core --test theory_v31 -- --nocapture
    cargo clippy --workspace --all-targets -- -D warnings

| Control | Result in this alpha |
|---|---|
| Fixed source, step 0.001 | Turning radius 0.613510383700748. Absolute kinetic error on return to radius 3 was 8.88e-16, compared with 4.22e-4 in 3.0. |
| Two prescribed fields, 1,000 deterministic smooth reversals | Maximum mismatch across position, velocity, mass and pulse was 1.11e-16 in the recorded run. |
| Three moving sources | Retraced 100 individual steps within 1e-12 after reversing all velocities. Particle order was also checked. |
| Vertical gravity | Started at rest and crossed the turning point in a separate finite step. |
| Plane of sources | Six incidence angles from 0 to 75 degrees. The Rust test uses a step of 1e-5. A separate browser-module run at 1e-6 gave a maximum angular error below 2.13e-6 degrees. |

The fixed-source control uses unit coefficients, $M=P=1/\sqrt{2}$, $m_0=10^{-5}$, $p_0=0.1$, $v_0=-\sqrt{0.9899999999}$ and $\beta=2\times10^{-5}$. The plane control supplies the analytic normal fields $G=-2\pi M$ and $L=\pi P/z$ at the start of each prescribed interval. It tests one carrier in an idealized plane field. These are numerical controls in model units. Neither a calibrated composite Earth nor a model of an optical material is implied.

See [the Rust tests](../crates/escentron-core/tests/theory_v31.rs), [the browser interface](wasm-interface.md) and the [3.0 research record](../research/v3.0/README.md).
