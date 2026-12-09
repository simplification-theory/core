//! Version 3: coupled gravitational, levitational and velocity integrators.
mod fields;
mod midpoint;

pub use fields::incident_fields;
pub use midpoint::{advance, advance_traced, StepTrace};

use crate::{EnergyBreakdown, FieldTotals, ParticleState, Vector3};

pub const THEORY_VERSION: &str = "3.0";
pub const ENERGY_REL_TOLERANCE: f64 = 1e-8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    pub k_g: f64,
    pub k_l: f64,
    pub k_k: f64,
    pub c_g: f64,
    pub c_l: f64,
    pub energy_floor: f64,
    pub k_wg: f64,
    pub k_wl: f64,
    pub hollow_ratio: f64,
    pub cosmic_energy: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    ReservoirFloor,
    NonFinite,
    EnergyMismatch,
}

impl Constants {
    pub fn validate(&self) -> Result<(), Error> {
        if [self.k_g, self.k_l, self.k_k, self.c_g, self.c_l,
            self.energy_floor, self.k_wg, self.k_wl, self.hollow_ratio,
            self.cosmic_energy].iter().all(|x| x.is_finite() && *x > 0.0)
            && self.energy_floor < self.cosmic_energy / 2.0 {
            Ok(())
        } else {
            Err(Error::InvalidInput)
        }
    }
}

pub fn energies(s: &ParticleState, c: &Constants) -> Result<EnergyBreakdown, Error> {
    c.validate()?;
    s.validate().map_err(|_| Error::InvalidInput)?;
    let e = EnergyBreakdown {
        gravitational: c.k_g * s.mass * s.mass,
        levitational: c.k_l * s.pulse * s.pulse,
        kinetic: c.k_k * s.velocity.magnitude_squared(),
    };
    if !e.total().is_finite() {
        return Err(Error::NonFinite);
    }
    if e.gravitational < c.energy_floor || e.levitational < c.energy_floor {
        return Err(Error::ReservoirFloor);
    }
    if (e.total() - c.cosmic_energy).abs() > ENERGY_REL_TOLERANCE * c.cosmic_energy {
        return Err(Error::EnergyMismatch);
    }
    Ok(e)
}

/// Every particle reads the same immutable previous state.
pub fn advance_system(states: &[ParticleState], c: &Constants, dt: f64)
    -> Result<Vec<ParticleState>, Error> {
    let mut next = Vec::with_capacity(states.len());
    let mut traces = Vec::with_capacity(states.len());
    advance_into(states, &mut next, &mut traces, c, dt, None)?;
    Ok(next)
}

/// Read only the previous buffer. The caller publishes the next buffer only on success.
/// Optional prescribed fields are an explicit laboratory input, not a second solver.
pub fn advance_into(states: &[ParticleState], next: &mut Vec<ParticleState>,
    traces: &mut Vec<StepTrace>, c: &Constants, dt: f64,
    prescribed: Option<&[FieldTotals]>) -> Result<(), Error> {
    c.validate()?;
    if !dt.is_finite() || dt <= 0.0 || prescribed.is_some_and(|f| f.len() != states.len()) {
        return Err(Error::InvalidInput);
    }
    for s in states { energies(s, c)?; }
    next.clear();
    traces.clear();
    for (i, s) in states.iter().enumerate() {
        let fields = match prescribed {
            Some(f) => f[i],
            None => incident_fields(states, i, c)?,
        };
        let (state, trace) = advance_traced(s, fields, c, dt)?;
        next.push(state);
        traces.push(trace);
    }
    Ok(())
}

fn add(a: Vector3, b: Vector3) -> Vector3 {
    Vector3::new(a.x + b.x, a.y + b.y, a.z + b.z)
}
fn scale(a: Vector3, s: f64) -> Vector3 {
    Vector3::new(a.x * s, a.y * s, a.z * s)
}
fn dot(a: Vector3, b: Vector3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
fn norm(a: Vector3) -> f64 {
    a.x.hypot(a.y).hypot(a.z)
}
