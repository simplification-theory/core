use super::{add, dot, energies, norm, scale, Constants, Error};
use crate::{FieldTotals, ParticleState, Vector3};

struct Coupling {
    direction: Vector3,
    bg: f64,
    bl: f64,
}

impl Coupling {
    fn candidate(&self, s: &ParticleState, c: &Constants, dt: f64, alpha: f64)
        -> ParticleState {
        let bg = alpha * self.bg;
        let bl = alpha * self.bl;
        let cg = (c.k_k / c.k_g) * bg;
        let cl = (c.k_k / c.k_l) * bl;
        let v = dot(s.velocity, self.direction);
        let denominator = 1.0 + bg * cg + bl * cl;
        let q = (v + bg * s.mass + bl * s.pulse) / denominator;
        let velocity = add(s.velocity, scale(self.direction, 2.0 * (q - v)));
        ParticleState {
            position: add(s.position, scale(add(s.velocity, velocity), dt * 0.5)),
            velocity,
            mass: s.mass - 2.0 * cg * q,
            pulse: s.pulse - 2.0 * cl * q,
        }
    }
}

fn feasible(s: &ParticleState, c: &Constants) -> bool {
    s.mass > 0.0 && s.pulse > 0.0
        && c.k_g * s.mass * s.mass >= c.energy_floor
        && c.k_l * s.pulse * s.pulse >= c.energy_floor
        && s.mass.is_finite() && s.pulse.is_finite()
        && s.velocity.is_finite() && s.position.is_finite()
}

/// Freeze the projected field coupling over one implicit midpoint step.
/// Saturation scales all coupled increments, never clips a reservoir.
pub fn advance(s: &ParticleState, fields: FieldTotals, c: &Constants, dt: f64)
    -> Result<ParticleState, Error> {
    let before = energies(s, c)?.total();
    if !dt.is_finite() || dt <= 0.0 {
        return Err(Error::InvalidInput);
    }
    let ag = scale(fields.gravitational.0, c.k_wg * s.mass);
    let al = scale(fields.levitational.0, c.k_wl * s.pulse);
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
        return Ok(next);
    }
    let direction = Vector3::new(a.x / length, a.y / length, a.z / length);
    let eta = (dot(ag, direction) / length).clamp(0.0, 1.0);
    let coupling = Coupling {
        direction,
        bg: dt * 0.5 * eta * length / s.mass,
        bl: dt * 0.5 * (1.0 - eta) * length / s.pulse,
    };
    if !coupling.bg.is_finite() || !coupling.bl.is_finite() || !eta.is_finite() {
        return Err(Error::NonFinite);
    }
    let full = coupling.candidate(s, c, dt, 1.0);
    let next = if feasible(&full, c) {
        full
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
        accepted
    };
    let after = energies(&next, c)?.total();
    if (after - before).abs() > 128.0 * f64::EPSILON * before {
        return Err(Error::EnergyMismatch);
    }
    Ok(next)
}
