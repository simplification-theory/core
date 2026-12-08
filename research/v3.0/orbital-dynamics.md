# Version 3.0 — Two-dimensional orbital experiments
Date: 2026-12-08. Research archive; no production core changes.

## Universal cosmic energy (mandatory invariant)
Every simple Escentron has the same constant E0, irrespective of position, velocity or acceleration:
\[
k_g m^2+k_l p^2+k_k\|v\|^2=E_0.
\]
A complex Escentron containing N simple Escentrons has total cosmic energy N E0 (sum of constituent energies). The simple-particle speed supremum is sqrt(E0/k_k); positive reservoirs reduce the attainable speed. Any effective complex velocity defined as a convex average of constituent velocities is bounded likewise. No independent energy may be injected when assigning initial velocity. For a rest state on the E0 surface, preserve p/m by scaling both reservoirs by sqrt(1-k_k|v|²/E0). Reject inadmissible initial conditions. This normalization is initialization only, not a per-step energy repair.

The first orbital experiment (v=0.5, proton initially at rest) is **invalid**: energies were 0.9802 and 1.2302. Individual preservation does not imply equality. It is superseded by the equal-energy experiments below.

## Model / numerical method
Coefficients all unity, E0=0.9802, prototype rest states P=(m,p)=(0.99,0.01), E=(0.01,0.99). Both particles freely evolve. Source hollow radius R=2e-5 p/m, fields zero inside it; reservoir floors m,p >=1e-5. Calculate pair acceleration a_g=m_i m_j/r² inward and a_l=p_i p_j/r³ outward; project with eta=clamp(a_g·a/|a|²,0,1). Apply the existing coupled midpoint update along the resultant unit vector, preserving velocity perpendicular to it. Both particles read previous state. Freeze coefficients/direction during each step. Common saturation multiplier preserves the energy identity. No direct reservoir transfer or artificial damping. See README and dynamic-hollow-saturation.md.

## Initially stationary proton
At r0=1, launch electron perpendicular to separation. Scale its internal reservoirs for every velocity; proton stays initially at rest but is not pinned. v=0.52 gives m_E=0.008509629434, p_E=0.842453313963. At T=2000:
| dt | min r | max r | net revolutions |
|---:|---:|---:|---:|
| .001 | .385989 | 2.252921 | 183.902 |
| .0005 | .385732 | 1.688551 | 210.511 |
| .00025 | .385604 | 1.511260 | 219.977 |
| .000125 | .385539 | 1.509486 | 212.866 |

No limiter events; finest energy error 5.16e-13. Speed scan found .52 minimizes RMS distance from 1 among sampled speeds at T=500, dt=.0005. Distance scan at v=.52: r0~1 best; at T=2000, dt=.000125 radial coefficient of variation (%) for r0=.996,1,1.004,1.008,1.012,1.02 is 25.09,23.62,23.38,23.35,23.49,23.88. At dt=.00025 r0=1 slightly beats 1.008. No unique optimum claimed. A joint coarse grid (160 cases, T=1000, dt=.002) is provided; stationary-proton runs do not establish near-circularity.

## General circular-orbit solution (arbitrary mass–pulse ratios and coefficients)

Let two simple Escentrons have the same universal cosmic energy \(E_0>0\), common positive energy coefficients \(k_g,k_l,k_k\), and common positive effective gravitational and levitational acceleration coefficients \(C_g,C_l\) (absorbing the corresponding field and work coefficients). Assume an isolated pair, both outside the other's hollow radius, with the saturation limiter inactive.

For arbitrary **actual moving-state** reservoirs \(m_1,p_1,m_2,p_2>0\), define
\[
G=C_g m_1m_2,\qquad L=C_l p_1p_2.
\]
At separation \(r\), the inward acceleration magnitude with sign is
\[
a(r)=\frac{G}{r^2}-\frac{L}{r^3}
=\frac{Gr-L}{r^3}.
\]
The two acceleration vectors are opposite and equal. The pair-neutral separation is
\[
\chi_{12}=\frac{L}{G}=\frac{C_l}{C_g}\frac{p_1p_2}{m_1m_2}.
\]
It is not generally unity and is distinct from either individual neutral radius.

For opposite tangential velocities of equal magnitude \(u\), each particle circles the common midpoint at radius \(r/2\). The geometric condition \(a=2u^2/r\) yields
\[
u^2=\frac{Gr-L}{2r^2},\qquad
V_{\rm rel}^2=4u^2=\frac{2(Gr-L)}{r^2}.
\]
These expressions use the **already normalized moving-state** reservoirs. They must be solved consistently with both cosmic-energy constraints \(k_gm_i^2+k_lp_i^2+k_ku^2=E_0\); one must not add kinetic energy to an already full rest state.

### Explicit solution from arbitrary rest-state ratios

Choose arbitrary positive ratios \(q_i=p_i^{(0)}/m_i^{(0)}\). Construct the rest prototypes on the universal energy surface:
\[
m_i^{(0)}=\sqrt{\frac{E_0}{k_g+k_l q_i^2}},\qquad
p_i^{(0)}=q_i m_i^{(0)}.
\]
Define
\[
G_0=C_gm_1^{(0)}m_2^{(0)},\qquad
L_0=C_lp_1^{(0)}p_2^{(0)},\qquad
A(r)=\frac{2(G_0r-L_0)}{r^2}.
\]
Both particles receive equal speed \(u=V_{\rm rel}/2\), so their reservoirs share the normalization factor \(s=\sqrt{1-k_ku^2/E_0}\). Consequently \(G=s^2G_0\), \(L=s^2L_0\), and \(V_{\rm rel}^2=A(r)(1-k_k V_{\rm rel}^2/(4E_0))\). Solving:
\[
\boxed{V_{\rm rel}(r)=\sqrt{\frac{A(r)}{1+k_k A(r)/(4E_0)}}},\qquad
\boxed{u(r)=\frac{V_{\rm rel}(r)}{2}}.
\]
Equivalently, writing \(\chi_{12}=L_0/G_0=(C_l/C_g)q_1q_2\),
\[
A(r)=2G_0\frac{r-\chi_{12}}{r^2}.
\]
Initialize \(m_i=sm_i^{(0)},p_i=sp_i^{(0)}\), with opposite tangential velocities. Each has cosmic energy exactly \(E_0\). In the continuous model, acceleration remains perpendicular to velocity, so both internal derivatives vanish and these constant reservoirs are self-consistent along the entire circular orbit.

### Existence, peak speed and inverse radii

A nonzero circular solution requires \(r>\chi_{12}\). At equality there is a static equilibrium; below it the resultant is outward. Also require \(r>\max(R_1,R_2)\) and both normalized reservoirs above the chosen numerical floors. The speed bound for each individual is \(u<\sqrt{E_0/k_k}\); the relative speed is not an individual particle speed.

For positive \(G_0,L_0\), differentiation gives \(A'(r)=2G_0(2\chi_{12}-r)/r^3\). Since the map from \(A\) to \(V_{\rm rel}^2\) is strictly increasing, the unrestricted circular family peaks at
\[
r_* = 2\chi_{12},\qquad A_*=\frac{G_0}{2\chi_{12}}=\frac{G_0^2}{2L_0},\qquad
V_*=\sqrt{\frac{A_*}{1+k_k A_* /(4E_0)}}.
\]
This peak is admissible only if the hollow and floor constraints permit it. It is a maximum-speed radius, not automatically a dynamical attractor.

For a prescribed positive relative speed \(V<2\sqrt{E_0/k_k}\), define
\[
B=\frac{V^2}{1-k_k V^2/(4E_0)}.
\]
Then \(Br^2-2G_0r+2L_0=0\), hence
\[
r_\pm=\frac{G_0\pm\sqrt{G_0^2-2BL_0}}{B}.
\]
There are two candidate radii for \(0<V<V_*\), one at \(V=V_*\), and none above it, before applying hollow/floor restrictions. The two radii are not asserted to have identical stability.

The earlier example follows directly from \(C_g=C_l=k_g=k_l=k_k=1\), \(E_0=0.9802\), and swapped prototypes \((0.99,0.01)\), \((0.01,0.99)\): \(G_0=L_0=0.0099\), \(\chi_{12}=1\), and the peak separation is 2. This generalization is analytical; the numerical evidence below concerns the original prototype pair only.

## Co-rotating pair: analytical circular family
With opposite equal tangential velocities of magnitude u, the two Escentrons rotate about the midpoint, each radius r/2. Their relative speed V=2u. Identical initial energy normalization s²=1-u²/E0 gives m_P m_E=p_P p_E=.0099 s². Thus the inward acceleration per particle is a=.0099 s²(r-1)/r³. The geometric condition for circular motion is a=2u²/r. Solving:
\[
A(r)=0.0198(r-1)/r^2,\qquad V^2=\frac{A(r)}{1+A(r)/(4E_0)}.
\]
For r>1, this defines a continuous family; V reaches its maximum at r=2. At r=1, V=0; r<1 has outward resultant and no such orbit. In continuous exact circular motion v·a=0, hence both internal derivatives vanish. This is derived from the model, not an added physical law.

| r | relative V | radial CV (%) at T=2000, dt=.0005 |
|---:|---:|---:|
|1.01|.013931583|.0009484|
|1.10|.040443553|.0163705|
|1.25|.056262264|.0272530|
|1.50|.066295307|.0273877|
|2.00|.070311866|.0178305|
|2.50|.068893015|.0111279|
|3.00|.066295307|.0072435|
|4.00|.060901462|.0035122|

At r=1.5, u=.0331476535, normalized high reservoir .9894449, low .00999439. T=5000:
| dt | min r | max r | CV (%) | turns |
|---:|---:|---:|---:|---:|
|.001|1.5|1.5071031|.136459|35.089994|
|.0005|1.5|1.5035599|.0683786|35.130287|
|.00025|1.5|1.5017805|.0342264|35.150498|

Finest run 20 million steps, no clamp, maximum absolute energy error 5.12e-13. Radial drift decreases roughly linearly with timestep, consistent with numerical discretization of frozen fields.

## Perturbation experiment
At r=1.5, perturb both opposite tangential velocities by ±1%, renormalizing both reservoirs so E0 stays fixed. T=5000, dt=.00025. Peak-to-peak radial span in time windows [0,1000), [4000,5000):
| perturbation | early | late |
|---|---:|---:|
| -1% | .00201014 | .00203151 |
| +1% | .00202061 | .00204206 |

Both remain bounded, but neither shows decay; evidence of finite-time orbital stability, not an attracting limit cycle. The nominal orbit is a member of a continuous family, not a uniquely selected radius. These are model results, not an empirical identification of hydrogen.

## Reproduction
Compile orbit_search.cpp with g++ -O3 -std=c++17. Arguments: relative speed, dt, duration, initial separation, optional fifth argument (any string) selects opposite half-speeds; otherwise proton initially stationary. Example: ./orbit_search 0.066295307 0.00025 5000 1.5 sym. Use full-precision formula for replication. CSV trace is written to orbit_trace.csv in working directory; timestamps label step start but state is after step (offset dt). Use orbit_grid.cpp for the coarse grid; its output is orbit_grid.csv. The standalone experimental code is not the Rust/WASM production core.

## Decision
Accept the orbital findings as a research milestone and move forward rather than requiring further verification before documenting. Keep open questions as research questions, not blockers. The universal E0 invariant is mandatory for every future experiment. No production integration or merge is performed by this research archive.
