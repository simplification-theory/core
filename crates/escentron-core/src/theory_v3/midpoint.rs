use super::{add, dot, energies, norm, scale, Constants, Error};
use crate::{FieldTotals, ParticleState, Vector3};

struct Coupling {
    direction: Vector3,
    bg: f64,
    bl: f64,
}

impl Coupling {
    fn candidate(&self, s: &ParticleState, c: &Constants, dt: f64, alpha: f64) -> ParticleState {
        let bg = alpha * self.bg;
        let bl = alpha * self.bl;
        let cg = (c.k_k / c.k_g) * bg;
        let cl = (c.k_k / c.k_l) * bl;
        let v = dot(s.velocity, self.direction);
        let denominator = 1.0 + bg * cg + bl * cl;
        let q = (v + bg * s.mass + bl * s.pulse) / denominator;
        // Compute q - v directly for weak fields.
        let dv = (bg * (s.mass - cg * v) + bl * (s.pulse - cl * v)) / denominator;
        let velocity = add(s.velocity, scale(self.direction, 2.0 * dv));
        ParticleState {
            position: add(s.position, scale(add(s.velocity, velocity), dt * 0.5)),
            velocity,
            mass: s.mass - 2.0 * cg * q,
            pulse: s.pulse - 2.0 * cl * q,
        }
    }
}

fn feasible(s: &ParticleState, c: &Constants) -> bool {
    s.mass > 0.0
        && s.pulse > 0.0
        && c.k_g * s.mass * s.mass >= c.energy_floor
        && c.k_l * s.pulse * s.pulse >= c.energy_floor
        && s.mass.is_finite()
        && s.pulse.is_finite()
        && s.velocity.is_finite()
        && s.position.is_finite()
}

/// Coupled response evaluated at the converged midpoint, before and after the floor limit.
#[derive(Debug, Clone, Copy)]
pub struct StepTrace {
    pub gravitational: Vector3,
    pub levitational: Vector3,
    pub resultant: Vector3,
    pub eta: f64,
    pub alpha: f64,
    pub acceleration: Vector3,
}

/// Solve the energy-preserving V3 equations from the original state with
/// one estimate of the common midpoint. Each iteration replaces this estimate.
pub(super) fn candidate(
    s: &ParticleState,
    end: &ParticleState,
    fields: FieldTotals,
    c: &Constants,
    dt: f64,
) -> Result<(ParticleState, StepTrace), Error> {
    let mass = 0.5 * (s.mass + end.mass);
    let pulse = 0.5 * (s.pulse + end.pulse);
    let before = energies(s, c)?.total();
    let ag = scale(fields.gravitational.0, c.k_wg * mass);
    let al = scale(fields.levitational.0, c.k_wl * pulse);
    let a = add(ag, al);
    let length = norm(a);
    if !ag.is_finite() || !al.is_finite() || !length.is_finite() {
        return Err(Error::NonFinite);
    }
    if a == Vector3::ZERO {
        let next = ParticleState {
            position: add(s.position, scale(s.velocity, dt)),
            ..*s
        };
        energies(&next, c)?;
        return Ok((
            next,
            StepTrace {
                gravitational: ag,
                levitational: al,
                resultant: a,
                eta: 0.0,
                alpha: 1.0,
                acceleration: Vector3::ZERO,
            },
        ));
    }
    let direction = Vector3::new(a.x / length, a.y / length, a.z / length);
    let eta = (dot(ag, direction) / length).clamp(0.0, 1.0);
    let coupling = Coupling {
        direction,
        bg: dt * 0.5 * eta * length / mass,
        bl: dt * 0.5 * (1.0 - eta) * length / pulse,
    };
    if !coupling.bg.is_finite() || !coupling.bl.is_finite() || !eta.is_finite() {
        return Err(Error::NonFinite);
    }
    let full = coupling.candidate(s, c, dt, 1.0);
    let (next, alpha) = if feasible(&full, c) {
        (full, 1.0)
    } else {
        let mut low = 0.0;
        let mut high = 1.0;
        let mut accepted = ParticleState {
            position: add(s.position, scale(s.velocity, dt)),
            ..*s
        };
        for _ in 0..64 {
            let mid = (low + high) * 0.5;
            let candidate = coupling.candidate(s, c, dt, mid);
            if feasible(&candidate, c) {
                low = mid;
                accepted = candidate;
            } else {
                high = mid;
            }
        }
        (accepted, low)
    };
    let after = energies(&next, c)?.total();
    if (after - before).abs() > 128.0 * f64::EPSILON * before {
        return Err(Error::EnergyMismatch);
    }
    let acceleration = scale(add(next.velocity, scale(s.velocity, -1.0)), 1.0 / dt);
    if !acceleration.is_finite() {
        return Err(Error::NonFinite);
    }
    Ok((
        next,
        StepTrace {
            gravitational: ag,
            levitational: al,
            resultant: a,
            eta,
            alpha,
            acceleration,
        },
    ))
}
