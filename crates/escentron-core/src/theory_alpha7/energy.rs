use super::{Constants, Error};
use crate::{EnergyBreakdown, ParticleState};

pub fn energies(state: &ParticleState, c: &Constants) -> Result<EnergyBreakdown, Error> {
    c.validate()?;
    state.validate().map_err(|_| Error::InvalidInput)?;
    let e = EnergyBreakdown {
        gravitational: c.k_g * state.mass * state.mass,
        levitational: c.k_l * state.pulse * state.pulse,
        kinetic: c.k_k * state.velocity.magnitude_squared(),
    };
    if !e.total().is_finite() { return Err(Error::NonFinite); }
    let tolerance = 32.0 * f64::EPSILON * c.energy_floor;
    if e.gravitational < c.energy_floor - tolerance ||
       e.levitational < c.energy_floor - tolerance {
        return Err(Error::ReservoirFloor);
    }
    Ok(e)
}
