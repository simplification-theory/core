use super::{add, norm, scale, Constants, Error};
use crate::{FieldTotals, GravitationalField, LevitationalField, ParticleState, Vector3};

/// Instantaneous V3 fields, including the exterior at the hollow boundary.
pub fn incident_fields(
    states: &[ParticleState],
    target: usize,
    c: &Constants,
) -> Result<FieldTotals, Error> {
    c.validate()?;
    let receiver = states.get(target).ok_or(Error::InvalidInput)?;
    for s in states {
        s.validate().map_err(|_| Error::InvalidInput)?;
    }
    along_step(receiver, receiver, states, states, Some(target), c)
}

/// Symmetric average of the radial factors. On a radial exterior segment
/// these are the exact spatial means of 1/r² and 1/r³. The discrete radial
/// gradient (d0 + d1)/(r0 + r1) also treats oblique endpoints symmetrically.
fn radial_factors(
    d0: Vector3,
    d1: Vector3,
    hollow: f64,
) -> Result<Option<(Vector3, f64, f64)>, Error> {
    let middle = add(scale(d0, 0.5), scale(d1, 0.5));
    let distance = norm(middle);
    if !distance.is_finite() || !hollow.is_finite() || hollow <= 0.0 {
        return Err(Error::NonFinite);
    }
    if distance < hollow {
        return Ok(None);
    }
    let half_chord = norm(add(scale(d0, 0.5), scale(d1, -0.5)));
    if !half_chord.is_finite() {
        return Err(Error::NonFinite);
    }
    // A possible crossing uses a midpoint sample, never an exterior
    // average through the hollow or a division by an endpoint at zero.
    let (a, b) = if distance - half_chord < hollow {
        (distance, distance)
    } else {
        (norm(d0), norm(d1))
    };
    let mean = a * 0.5 + b * 0.5;
    let direction = scale(middle, mean.recip());
    let inv_square = (1.0 / a) * (1.0 / b);
    let inv_cube = inv_square * (0.5 / a + 0.5 / b);
    Ok(Some((direction, inv_square, inv_cube)))
}

pub(super) fn along_step(
    start: &ParticleState,
    end: &ParticleState,
    sources: &[ParticleState],
    endpoints: &[ParticleState],
    target: Option<usize>,
    c: &Constants,
) -> Result<FieldTotals, Error> {
    let mut gravity = Vector3::ZERO;
    let mut levitation = Vector3::ZERO;
    for (i, (source, next)) in sources.iter().zip(endpoints).enumerate() {
        if Some(i) == target {
            continue;
        }
        let m = 0.5 * (source.mass + next.mass);
        let p = 0.5 * (source.pulse + next.pulse);
        let hollow = c.hollow_ratio * (p / m);
        let d0 = add(start.position, scale(source.position, -1.0));
        let d1 = add(end.position, scale(next.position, -1.0));
        if let Some((direction, g, l)) = radial_factors(d0, d1, hollow)? {
            gravity = add(gravity, scale(direction, -c.c_g * m * g));
            levitation = add(levitation, scale(direction, c.c_l * p * l));
        }
    }
    if !gravity.is_finite() || !levitation.is_finite() {
        return Err(Error::NonFinite);
    }
    Ok(FieldTotals {
        gravitational: GravitationalField(gravity),
        levitational: LevitationalField(levitation),
    })
}
