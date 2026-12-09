//! Reference dynamics for the approved three postulates, revision alpha.7.
mod energy;
mod fields;
mod work;
mod evolution;

pub use energy::energies;
pub use fields::incident_fields;
pub use work::{WorkVectors, WorkExchange};
pub use evolution::{advance, advance_system};

use crate::Vector3;

pub const THEORY_VERSION: &str = "2.0-alpha.7";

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
    pub reference_dt: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    SingularField,
    ReservoirFloor,
    NonFinite,
    EnergyMismatch,
}

impl Constants {
    pub fn validate(&self) -> Result<(), Error> {
        if [self.k_g, self.k_l, self.k_k, self.c_g, self.c_l,
            self.energy_floor, self.k_wg, self.k_wl, self.reference_dt]
            .iter().all(|x| x.is_finite() && *x > 0.0) {
            Ok(())
        } else { Err(Error::InvalidInput) }
    }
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
