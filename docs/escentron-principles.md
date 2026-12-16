# The Simplification Theory
## Principles of the Escentron

Nima Amin · Author-approved principles · 16 December 2026

This document separates the scope of the theory, the properties of a single Escentron, its dynamics and the choices needed to calculate trajectories. It records the common-clock proposal alongside the existing V3.1 reference model. It introduces no change to the solver.

[Read the public introduction](https://simplificationtheory.org/theory/postulates/) · [Reference solver](v3-core.md)

## 0. Scope

**H1 · Composition.** Every physical particle can be represented by a configuration of one or more Escentrons. This is a claim about what particles are made of. Representing an entire configuration by a single effective state requires an additional assumption.

**H2 · Identity.** All elementary Escentrons obey the same laws with the same intrinsic constants, including cosmic energy $E_{c,1}$ and inertial mass $\mu_1$. States can differ. This is a claim about the class of elementary Escentrons.

H1 and H2 are separate hypotheses. A particle shown to require a non-Escentron constituent would contradict H1 as stated. Two elementary Escentrons shown to require different intrinsic laws would contradict H2. The single-particle equations can still be studied within a narrower domain. Applying the same work and time laws to every elementary constituent also requires those laws to be postulated. Effective descriptions of composite systems need their own derivation.

## I. Fundamental principles

### F1 · Internal conservation

An Escentron has three reservoirs. Its gravitational, levitational and kinetic energies may change, while their sum remains constant for that Escentron.

$$
E_g+E_\ell+E_k=E_c
$$

An external field can change the distribution. No external contribution enters the cosmic energy budget.

### F2 · Exclusive quadratic dependence

Each reservoir energy is proportional to the square of a single property. The coefficients are positive constants for an elementary Escentron.

$$
E_g=k_gm^2,\qquad E_\ell=k_\ell p^2,\qquad
E_k=k_k\|\mathbf v\|^2,\qquad k_k=\frac{\mu}{2}
$$

The state variables are gravitational mass $m>0$, pulse $p>0$, velocity $\mathbf v$ and position $\mathbf x$. Inertial mass $\mu$ is fixed independently of $m$. Velocity carries direction as well as speed. The kinetic reservoir measures only the squared speed. The operational link between velocity and displacement appears in D3.

### F3 · Exterior fields

For a source $j$ and receiver $i$, write $\mathbf r=\mathbf x_i-\mathbf x_j$, $r=\|\mathbf r\|$ and $\hat{\mathbf r}=\mathbf r/r$. In the exterior domain of $j$,

$$
\mathbf F_{g,j\to i}=-C_g\frac{m_j}{r^2}\hat{\mathbf r},
\qquad
\mathbf F_{\ell,j\to i}=C_\ell\frac{p_j}{r^3}\hat{\mathbf r}.
$$

Both coefficients are positive. Source properties determine the fields. Receiver properties enter the response.

### F4 · Superposition within channels

Each Escentron receives two vector sums over other sources. Each contribution uses the field law appropriate to its distance.

$$
\mathbf G_i=\sum_{j\ne i}\mathbf F_{g,j\to i},
\qquad
\mathbf L_i=\sum_{j\ne i}\mathbf F_{\ell,j\to i}.
$$

Compute these sums before evaluating the receiver’s response.

## II. Dynamics

### D1 · Work and allowed transfers

**Definitions.** The potential energy of an Escentron is $E_p=E_g+E_\ell$. Work is energy transferred between the kinetic reservoir and either or both potential reservoirs. A positive signed transfer enters the kinetic reservoir.

**Independent restriction.** The kinetic reservoir is the only route between the gravitational and levitational reservoirs. A direct transfer is forbidden.

$$
E_g\;\longleftrightarrow\;E_k\;\longleftrightarrow\;E_\ell,
\qquad Q^{\rm direct}_{g\leftrightarrow\ell}=0
$$

Let $q_g$ and $q_\ell$ denote signed transfers into the kinetic reservoir along the two permitted paths over an interval. D1 gives $\Delta E_g=-q_g$ and $\Delta E_\ell=-q_\ell$. By F1, the net work satisfies

$$
W=q_g+q_\ell=\Delta E_k=-\Delta E_p.
$$

Conservation alone would also allow a direct transfer from $E_g$ to $E_\ell$ with no change in $E_k$. This is why the path restriction has independent content. The signed balance by itself cannot identify the path taken. The reference allocation rule in III.A adds a constraint on simultaneous transfers within one accepted step.

### D2 · Three coupled feedback loops

Model the Escentron as a machine with two scalar integrators and one vector integrator. Each accumulates a change in its state. The updated state feeds back into the response to the incident fields.

$$
\mathbf s=(m,p,\mathbf v),\qquad
\mathbf s'=\mathbf s+\Delta\mathbf s,\qquad
\Delta\mathbf s=\mathcal R(\mathbf s,\mathbf G,\mathbf L,\Delta t)
$$

Here $\mathcal R$ denotes the coupled response over an interval, with the incident fields understood over that interval. F1 constrains the three outputs. In particular, three feedback loops do not imply three independently adjustable energy budgets.

| Feedback variable | Its role in the reference response | Updated by |
|---|---|---|
| $m$ | Weights the gravitational field | Gravitational share of work |
| $p$ | Weights the levitational field | Levitational share of work |
| $\mathbf v$ | Determines the change of kinetic energy together with the response | Combined vector response |

### D3 · One clock for work and motion

One clock tick advances the internal response and position over the same interval. The clock tick is distinct from the state variable called pulse, $p$.

$$
\Delta t_{\rm work}=\Delta t_{\rm motion}=\Delta t>0
$$

**Motion** is change in position. The open path from velocity to position integrates the velocity over this interval.

$$
\Delta\mathbf x=\int_t^{t+\Delta t}\mathbf v(u)\,du
=\mathbf v_{\rm avg}\Delta t
$$

Position is absent from the local controller once the two incident fields have been supplied. At the system level, positions determine the next field geometry. The open path is therefore local to the individual machine.

**Interpretation of time.** The proposed physical interpretation associates elapsed time with the finite response of the machine. The common interval describes work and motion even when net work vanishes. It leaves the duration of a physical tick undetermined. The model currently supplies an interval to the solver. A minimum time quantum, a separate delay constant and a derivation of time from the magnitude of work are outside this specification.

### D4 · Finite fields

For every fixed admissible source state, both fields remain bounded throughout space. A positive inner radius separates the exterior law from the interior model.

$$
R_j>0,\qquad
\sup_{\mathbf r}\|\mathbf F_{a,j}(\mathbf r)\|<\infty,
\qquad a\in\{g,\ell\}
$$

This does not require the two fields to have identical interior profiles. Boundedness alone does not determine the existence or shape of an empty cavity.

### D5 · Composite representation

When a group of $N$ elementary Escentrons is represented as one effective Escentron, use a shared cosmic energy budget and additive inertia.

$$
E_{c,N}=NE_{c,1},\qquad \mu_N=N\mu_1,\qquad N\ge1
$$

The energy sum follows from counting identical budgets if all energy remains represented. The additional modeling claim is that one effective state can represent the group and that its inertia is additive. Resolving internal motion, effective source strength and the range of validity of this reduction requires further modeling. The reference core below covers elementary Escentrons.

## III. From principles to a calculable model

The solver uses $E_0=E_{c,1}$, $K=E_k$, $\eta=\eta_g$ and $h=\Delta t$ for one accepted numerical step. Here $\mathbf G$ and $\mathbf L$ denote the two total incident fields, written as $\vec F_g$ and $\vec F_\ell$ on the website. The website's $\kappa_i$ for energy coefficients corresponds to $k_i$ here.

### A. Physical response choices in the reference model

In smooth regions with inactive energy limits, the V3 response is

$$
\mathbf a_g=k_{wg}m\mathbf G,\qquad
\mathbf a_\ell=k_{w\ell}p\mathbf L,\qquad
\frac{d\mathbf v}{dt}=\mathbf a=\mathbf a_g+\mathbf a_\ell .
$$

The same law applies during acceleration, braking and passage through rest. For $\mathbf a\ne0$, define

$$
\eta_g=\operatorname{clip}_{[0,1]}
\frac{\mathbf a_g\cdot\mathbf a}{\|\mathbf a\|^2},
\qquad \eta_\ell=1-\eta_g,
\qquad q_i=\eta_i W.
$$

A zero resultant gives zero response and both transfers vanish. With nonzero response, each nonzero transfer has the sign of the net work in that step. This additional rule excludes simultaneous opposite transfers in one step. D1 alone only specifies the allowed paths. Across multiple steps the kinetic reservoir may receive energy from one channel and later release it to the other.

The V3.1 reference uses $R_j=\beta p_j/m_j$ and zero fields for $r<R_j$. At $r=R_j$ it uses the exterior laws. An alternative studied for composite and capture experiments uses inward gravity linear in radius and zero levitation inside. Changing an interior profile or a response coefficient can change physical predictions even as the numerical step tends to zero.

### B. Numerical realization

The reference solver uses one accepted interval $h$ for both the velocity and position updates. With endpoint means $\bar{\mathbf v}=(\mathbf v+\mathbf v')/2$ and analogous means for $m,p$, its coupled equations include

$$
\Delta\mathbf x=h\bar{\mathbf v},\qquad
\Delta\mathbf v=h\alpha\mathbf a,\qquad
W=2k_k\bar{\mathbf v}\cdot\Delta\mathbf v.
$$

The work expression is an exact quadratic difference. The endpoint mean for displacement is a numerical approximation to the interval average. The solver evaluates the response and shares consistently with the candidate endpoints.

$$
2k_g\bar m\,\Delta m=-\eta_g W,\qquad
2k_\ell\bar p\,\Delta p=-\eta_\ell W.
$$

The common limiter $0\le\alpha\le1$ reduces the coupled response when a withdrawal would cross the chosen floor. The solver accepts only a converged state. Iterations within a step advance no additional time. Reducing $h$ refines numerical resolution. It does not establish a physical tick size.

### C. Empirical interpretation

Calibration must specify model units, a frame for the velocity, coefficients and a mapping from simulated states to measured quantities. Numerical convergence tests the calculation. Comparison with independently measured observables tests the physical choices. A change to the numerical solver should preserve the converged predictions of the same model.

## Three consistency checks

| Case | Work | Motion |
|---|---|---|
| Free motion at constant nonzero velocity | $W=0$ | $\Delta\mathbf x=\mathbf v\Delta t$ |
| A change of direction at equal endpoint speeds | $W=0$ over the interval | $\Delta\mathbf v$ can be nonzero |
| A smooth turn at instantaneous rest | $dE_k/dt=0$ at the turn | Acceleration can remain nonzero |

These checks explain why a shared interval is useful even when work is zero. They also show why a scalar energy balance cannot determine the direction of motion.

## Logical status and version boundary

F1–F4 specify the elementary model. D1–D5 add restrictions, definitions and modeling assumptions. This hierarchy organizes the assumptions by dependency. Formal independence and completeness remain unproved. The net-work identity follows from F1 and D1. No further conservation axiom is needed. The time interpretation and composite reduction remain research hypotheses.

The implementation reference is [Escentron 3.1-alpha.1](v3-core.md). Its velocity update and clipped allocation replace the direct kinetic-vector update and signed shares of the 28 November draft. The later Alpha 7 already clipped shares, using work vectors for its projection. V3 projects acceleration responses. The feedback description and common-clock interpretation are part of this proposal.
