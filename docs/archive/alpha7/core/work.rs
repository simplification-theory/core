use super::{add, dot, norm, scale, Constants, Error};
use crate::{EnergyBreakdown, FieldTotals, ParticleState, Vector3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkVectors {
    pub gravitational: Vector3,
    pub levitational: Vector3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkExchange {
    pub work: WorkVectors,
    pub factor: f64,
    pub kinetic_vector: Vector3,
    pub kinetic_change: f64,
    pub gravitational_share: f64,
    pub levitational_share: f64,
    pub gravitational_transfer: f64,
    pub levitational_transfer: f64,
}

impl WorkVectors {
    /// Coefficients already include the reference step duration.
    pub fn from_fields(state: &ParticleState, fields: FieldTotals, c: &Constants, dt: f64)
        -> Result<Self, Error> {
        c.validate()?;
        state.validate().map_err(|_| Error::InvalidInput)?;
        if !dt.is_finite() || dt <= 0.0 { return Err(Error::InvalidInput); }
        let ratio = dt / c.reference_dt;
        let work = Self {
            gravitational: scale(fields.gravitational.0, c.k_wg * state.mass * ratio),
            levitational: scale(fields.levitational.0, c.k_wl * state.pulse * ratio),
        };
        if !work.gravitational.is_finite() || !work.levitational.is_finite()
            || !work.total().is_finite() { return Err(Error::NonFinite); }
        Ok(work)
    }

    pub fn total(self) -> Vector3 {
        add(self.gravitational, self.levitational)
    }

    fn scaled(self, factor: f64) -> Self {
        Self {
            gravitational: scale(self.gravitational, factor),
            levitational: scale(self.levitational, factor),
        }
    }

    fn exchange(self, j: Vector3, factor: f64) -> Result<WorkExchange, Error> {
        let work = self.scaled(factor);
        let w = work.total();
        let next = add(j, w);
        let length = norm(w);
        let (ag, al, delta) = if length == 0.0 {
            (0.0, 0.0, 0.0)
        } else {
            // Equivalent projection using a unit vector to avoid squaring small work.
            let unit = Vector3::new(w.x / length, w.y / length, w.z / length);
            let ag = (dot(work.gravitational, unit) / length).clamp(0.0, 1.0);
            let denominator = norm(next) + norm(j);
            // Stable form of |J'| - |J|.
            let delta = if denominator > 0.0 {
                dot(w, scale(add(next, j), 1.0 / denominator))
            } else { 0.0 };
            (ag, 1.0 - ag, delta)
        };
        let qg = ag * delta;
        let ql = delta - qg;
        if !next.is_finite() || ![ag, al, delta, qg, ql].iter().all(|x| x.is_finite()) {
            return Err(Error::NonFinite);
        }
        Ok(WorkExchange {
            work, factor, kinetic_vector: next, kinetic_change: delta,
            gravitational_share: ag, levitational_share: al,
            gravitational_transfer: qg, levitational_transfer: ql,
        })
    }

    pub fn limited(self, j: Vector3, e: EnergyBreakdown, floor: f64) -> Result<WorkExchange, Error> {
        if !j.is_finite() || !floor.is_finite() || floor <= 0.0 ||
            !e.total().is_finite() || e.gravitational <= 0.0 ||
            e.levitational <= 0.0 || e.kinetic < 0.0 {
            return Err(Error::InvalidInput);
        }
        let fits = |x: &WorkExchange| {
            x.gravitational_transfer <= (e.gravitational - floor).max(0.0)
                && x.levitational_transfer <= (e.levitational - floor).max(0.0)
        };
        let full = self.exchange(j, 1.0)?;
        if fits(&full) { return Ok(full); }
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..64 {
            let mid = (low + high) * 0.5;
            if fits(&self.exchange(j, mid)?) { low = mid; }
            else { high = mid; }
        }
        self.exchange(j, low)
    }
}
