# Simplification Theory — v3.0

**Decision date:** 2026-12-01  
**Status:** Approved version designation; experimental mathematical architecture, not a released core implementation.

## Architectural milestone

Replace sequential gravitational and levitational updates with one coupled, energy-conserving integration cycle. The internal states are gravitational mass m, pulse p and velocity vector v. Gravity and levitation remain separate linear field superpositions; Cross Effect is excluded.

## Equations

E_g = k_g m², E_l = k_l p², E_k = k_k (v·v), E_c = E_g + E_l + E_k.

Define a_g = k_wg m F_g, a_l = k_wl p F_l, a = a_g + a_l.

For nonzero a, eta_g = clamp((a_g·a)/(a·a), 0, 1), eta_l = 1 − eta_g. Define G = eta_g a/m and L = eta_l a/p for positive m,p. When a = 0, no internal or kinetic update occurs; existing velocity still advances position.

Freeze G,L within each step. The coupled equations are:

- dv/dt = m G + p L
- dm/dt = −(k_k/k_g) v·G
- dp/dt = −(k_k/k_l) v·L

Their energy derivative sums to zero. This uses the approved projection allocation rule, not separate sequential field application.

## One-dimensional implicit midpoint implementation

b_g = h G/2, b_l = h L/2, c_g = (k_k/k_g)b_g, c_l = (k_k/k_l)b_l.

v_mid = (v + b_g m + b_l p)/(1 + b_g c_g + b_l c_l).

v' = 2 v_mid − v; m' = m − 2 c_g v_mid; p' = p − 2 c_l v_mid; x' = x + h v_mid.

For fixed effective fields this preserves the quadratic energy invariant in exact arithmetic, without square roots or exponentials in the state update. The full 3D solver remains to be implemented and validated.

## Recorded experimental evidence

Source: accompanying merged_integrators.cpp and merged_integrators.csv, 21 recorded runs; 1D, k_g=k_l=1, k_k=0.001, field/work coefficients unity. Both particles updated from prior state.

- Neutral pair m=p=1, r=1, v=0: exact unchanged state in recorded runs to T=10000 at h=0.01, 0.001, 0.0001 (up to 100 million steps per run).
- Identical pair r=2: first return separation 2.00529385761, 2.00052730757, 2.00005271013 at h=0.001, 0.0001, 0.00001 respectively. Numerical drift decreases; natural damping not established.
- Asymmetric pair (0.99,0.01), (0.01,0.99), r=10, initially at rest: at T=200, h=0.00001, separation 5.88968342171; m_A=0.989999698657, p_A=0.01, m_B=0.00997012237026, p_B=0.99. Identity retained over this interval, binding not established.
- Close identical pair r=0.001: minimum recorded E_l=0.00101374154436 at h=1e-9, T=0.001. Irreversible depletion not established; comparison runs use unequal physical durations.
- Maximum recorded absolute energy error across all rows: 1.74e-11. No limiter activations recorded.

## Limitations and open decisions

The experimental code actually limits mass/pulse to 15% of their previous values when its emergency limiter triggers, equivalent to retaining 2.25% of previous reservoir energy, not 15% energy. This is not a ratified physical law; it was inactive in recorded runs. Behavior at zero mass/pulse, singular fields and near-zero resultant must be validated. No claim of natural damping, irreversible depletion, physical validity or stable hydrogen follows from these runs. The evidence files are archived as supplied, not independently rerun for this record.

## Version control decision

v3.0 supersedes the proposed Alpha 8 designation for this architecture. Alpha 7 remains unchanged. This archive is committed to a separate branch of the private repository; no website deployment or core integration is authorized.
