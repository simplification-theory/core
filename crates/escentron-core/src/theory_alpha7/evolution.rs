use super::{add, energies, incident_fields, norm, scale, Constants, Error, WorkVectors};
use crate::{FieldTotals, ParticleState, Vector3};

/// The spatial integrator is provisional, separate from the energy update.
pub fn advance(state: &ParticleState, fields: FieldTotals, c: &Constants, dt: f64)
    -> Result<ParticleState, Error> {
    let e = energies(state, c)?;
    let raw = WorkVectors::from_fields(state, fields, c, dt)?;
    let j = scale(state.velocity, c.k_k * norm(state.velocity));
    let exchange = raw.limited(j, e, c.energy_floor)?;
    let next_j = exchange.kinetic_vector;
    let kinetic = norm(next_j);
    let velocity = if exchange.work.total() == Vector3::ZERO {
        state.velocity
    } else if kinetic == 0.0 {
        Vector3::ZERO
    } else {
        scale(scale(next_j, 1.0 / kinetic), (kinetic / c.k_k).sqrt())
    };
    let qg = exchange.gravitational_transfer;
    let ql = exchange.levitational_transfer;
    let eg = e.gravitational - qg;
    let el = e.levitational - ql;
    let tolerance = 64.0 * f64::EPSILON * e.total();
    if eg < c.energy_floor - tolerance || el < c.energy_floor - tolerance {
        return Err(Error::ReservoirFloor);
    }
    let next = ParticleState {
        position: add(state.position, scale(add(state.velocity, velocity), dt * 0.5)),
        velocity,
        mass: if qg == 0.0 { state.mass } else { (eg.max(c.energy_floor) / c.k_g).sqrt() },
        pulse: if ql == 0.0 { state.pulse } else { (el.max(c.energy_floor) / c.k_l).sqrt() },
    };
    let check = energies(&next, c)?;
    if (check.total() - e.total()).abs() > tolerance { return Err(Error::EnergyMismatch); }
    Ok(next)
}

/// All particles respond to the same previous state, without scripted collisions.
pub fn advance_system(states: &[ParticleState], c: &Constants, dt: f64)
    -> Result<Vec<ParticleState>, Error> {
    c.validate()?;
    if !dt.is_finite() || dt <= 0.0 { return Err(Error::InvalidInput); }
    states.iter().enumerate().map(|(i, state)| {
        advance(state, incident_fields(states, i, c)?, c, dt)
    }).collect()
}
