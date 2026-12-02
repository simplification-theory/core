# Version 3.0 — From coupled integrators to controlled depletion

**Research milestone: 1–2 December 2026.** This page documents an experimental branch of the Simplification Theory. The current browser laboratory remains on Alpha 7. The findings below concern the mathematical model, not experimentally established particle physics.

## The question {#question}

Can an Escentron undergo a lasting change in its internal structure during a collision, while preserving its cosmic energy? Our goal is to understand whether repeated interactions could eventually produce damping and gravitational capture without artificial friction or direct transfer between the gravitational and levitational reservoirs.

We chose head-on collisions as deliberately extreme stress tests, not as a claim about their frequency in nature or about the Big Bang.

## Three coupled integrators {#integrators}

The first architectural change was to treat gravitational mass $m$, pulse $p$, and velocity $\vec v$ as coupled dynamical states. The three energy reservoirs are

$$
E_g=\kappa_g m^2,\qquad E_\ell=\kappa_\ell p^2,\qquad E_k=\kappa_k\vec v\cdot\vec v.
$$

$$
E_c=E_g+E_k+E_\ell.
$$

Inertial mass is distinct from gravitational mass. The kinetic coefficient includes the constant inertial scale.

Applying gravity and levitation in separate sequential substeps caused an artificial transfer through the kinetic reservoir, even at the neutral resting configuration. Alternating the order reduced this bias. Combining the two responses in one cycle removes the ordering mechanism entirely.

Define experimental acceleration contributions (not work vectors)

$$
\vec a_g=\kappa_{wg}m\vec F_g,\quad
\vec a_\ell=\kappa_{w\ell}p\vec F_\ell,\quad
\vec a=\vec a_g+\vec a_\ell.
$$

For nonzero resultant, allocate feedback through the existing projection rule:

$$
\eta_g=\operatorname{clamp}\left(\frac{\vec a_g\cdot\vec a}{\vec a\cdot\vec a},0,1\right),\qquad \eta_\ell=1-\eta_g.
$$

Define effective fields $\vec G=\eta_g\vec a/m$ and $\vec L=\eta_\ell\vec a/p$. If the resultant vanishes, internal and kinetic states remain unchanged and position advances at the existing velocity.

$$
\begin{aligned}
\dot{\vec v}&=m\vec G+p\vec L,\\
\dot m&=-\frac{\kappa_k}{\kappa_g}\vec v\cdot\vec G,\\
\dot p&=-\frac{\kappa_k}{\kappa_\ell}\vec v\cdot\vec L.
\end{aligned}
$$

The energy derivative vanishes algebraically. The field superposition remains linear before the projection. No direct gravitational-to-levitational energy channel is introduced.

## One cycle without square roots {#midpoint}

For the one-dimensional prototype, freeze the effective fields during a step of duration $h=\Delta t$. With a common response scale $0\leq\alpha\leq1$, define

$$
b_g=\frac{\alpha hG}{2},\qquad b_\ell=\frac{\alpha hL}{2}.
$$

$$
u=\frac{v+b_gm+b_\ell p}{1+(\kappa_k/\kappa_g)b_g^2+(\kappa_k/\kappa_\ell)b_\ell^2}.
$$

$$
\begin{aligned}
v'&=2u-v,\\
m'&=m-2(\kappa_k/\kappa_g)b_gu,\\
p'&=p-2(\kappa_k/\kappa_\ell)b_\ell u,\\
x'&=x+hu.
\end{aligned}
$$

Here $u$ is the midpoint velocity. The update conserves energy in exact arithmetic: substituting the midpoint increments into the difference of the quadratic energies gives zero. At a neutral resting configuration the resultant is zero, so the state stays exactly at rest. The archived neutral-pair runs report no change over up to 100 million steps. The general three-dimensional implementation remains open.

## Why stronger collisions were not enough {#reversibility}

High-speed collisions initially appeared to produce depletion. Refining the numerical timestep generally reduced the apparent permanent change. In symmetric one-dimensional motion, the velocity cancels when the internal-state equations are expressed in terms of separation. A trajectory retracing its path can therefore undo its earlier changes. This motivated a search for a different mechanism.

We explored a direct reservoir-transfer valve and then a finite response time. Neither is adopted here: the first introduces an unwanted direct channel, and the second introduces an additional memory state and a new physical assumption. A possible relationship between a response scale and Planck's constant remains speculative; no numerical coincidence establishes one.

## The hollow Escentron {#hollow}

We next tested a field-free interior. For a source particle $a$, both its emitted fields vanish when the receiving center lies inside its hollow radius $R_a$. Outside, the ordinary inverse-square gravitational and inverse-cube levitational fields remain active. This is a proposed model rule, not a deduction from the existing postulates.

For identical particles with unit initial mass, pulse and coefficients, positions $-1,+1$ and velocities $+100,-100$, a fixed-radius scan reported a transition near $R=0.217188$ between reflection and transmission. This is a collision-dependent threshold, not a universal constant. A fixed cavity by itself did not establish lasting depletion.

The decisive next experiment used complementary internal states:

| Initial quantity | Proton-like prototype | Electron-like prototype |
| --- | ---: | ---: |
| Gravitational mass | 0.99 | 0.01 |
| Pulse | 0.01 | 0.99 |
| Position | -1 | 1 |
| Velocity | 100 | -100 |
| Cosmic energy | 10000.9802 | 10000.9802 |
| Abstract balance | 0.010101 | 99 |

These labels denote model states, not measured proton or electron properties. All energy, work and field coefficients are unity in normalized simulation units.

## A dynamic hollow radius {#dynamic-radius}

Instead of treating the cavity as fixed, we made it a function of the source's instantaneous internal state:

$$
R_a(t)=\beta\chi_a(t)=\beta\frac{p_a(t)}{m_a(t)}.
$$

Here $\beta$ is a dimensionless experimental fraction in normalized coordinates. A dimensional implementation must specify the corresponding length conversion. A source's radius is evaluated from its old state at each synchronous numerical step.

The receiver can be inside one source's cavity while the other receiver is outside its partner's cavity. The response is therefore asymmetric even with equal initial cosmic energy. As internal states change, the boundaries expand or contract, creating a new feedback mechanism without a direct internal transfer channel.

In the archived unclamped run at $\beta=0.00002$, the electron-like radius expanded from 0.00198 to approximately 0.364, and subsequently collapsed as pulse approached zero. The run stopped before a negative state was accepted. This identified a saturation event, not yet a completed collision.

## Saturation without loss of cosmic energy {#saturation}

The model requires positive gravitational mass and pulse. Simply clipping either state after integration would generally change cosmic energy. Instead, select a common response factor $\alpha$ in the coupled midpoint equations so the resulting states satisfy

$$
m'\geq m_{\min},\qquad p'\geq p_{\min}.
$$

The positive floors are numerical experimental parameters, equivalent to reservoir floors $\kappa_gm_{\min}^2$ and $\kappa_\ell p_{\min}^2$. The full step is attempted first. When infeasible, the prototype searches by bisection for a feasible reduced response. All three coupled states are updated together with that same factor; position still advances through the physical step $h$. This preserves the quadratic energy identity for every accepted response factor. The current bisection assumes a usable feasible interval; a robust analytic boundary solver remains a future task.

This is the central milestone: the saturation event can now be followed without allowing negative internal states or intentionally discarding energy.

## Recorded collision results {#results}

The following values were transcribed from the archived C++ output (v3_dynamic_clamp.csv). They have not been independently rerun for this publication. At $\beta=0.00002$, speed 100, a common floor of 0.00001, and observation time 0.05:

| Maximum step | Final electron-like mass | Final electron-like pulse |
| ---: | ---: | ---: |
| 0.0000001 | 1.26038761 | 0.00001 |
| 0.00000001 | 1.26000210 | 0.00001 |
| 0.000000001 | 1.25996354 | 0.00001 |

At the finest listed step, the proton-like state is also substantially changed: mass 0.000354112238, pulse 78.6734472. The electron-like mass rises by approximately 126 times; its levitational reservoir is nearly exhausted relative to its initial value. The maximum absolute cosmic-energy error for that run is 0.00000213, approximately $2.13\times10^{-10}$ relative to initial cosmic energy.

Floor sensitivity at the same finest step:

| Common floor | Final electron-like mass | Final electron-like pulse |
| ---: | ---: | ---: |
| 0.001 | 0.00549484425 | 0.001 |
| 0.00001 | 1.25996354 | 0.00001 |
| 0.0000001 | 1.25996336 | 0.0000001 |

The two smaller floors produce similar electron-like mass at the observation endpoint, but the larger floor produces qualitatively different behavior. The result is therefore not a proof of independence from the boundary law.

## What this establishes, and what remains open {#limitations}

The algebra establishes energy conservation of the scaled midpoint update in exact arithmetic. The archived finite-time runs suggest a lasting internal-state change over the measured interval even under timestep refinement. No direct reservoir channel, response delay or velocity friction is active in the final experiment.

However, no center crossing was recorded in the 14 clamped runs. The highlighted run ended at the time limit, with separation approximately 1.76385 and both particles moving in the positive direction; it is not evidence of gravitational capture or a completed transmission. The prototype stops at a finite observation horizon and does not establish permanent irreversibility. The field-free boundary is discontinuous and sampled at step boundaries, not resolved by exact moving-boundary event detection. Saturation is itself a new, potentially irreversible rule. Energy conservation alone does not establish momentum conservation, physical validity or natural damping.

Next steps are to independently reproduce the runs, resolve moving-boundary events, test the joint timestep and floor limits, examine long-time separation and repeated impacts, verify momentum and multidimensional behavior, and derive an efficient safe response limiter. A stable hydrogen-like configuration and a physically justified microscopic scale remain research goals.

## Research record {#record}

Version 3.0 is a separate experimental architecture, not Alpha 8 and not a replacement of the currently deployed laboratory. The private core repository retains the mathematical research record. This public page records the discovery process and its limitations; it does not deploy new simulation code.
