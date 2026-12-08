use super::{add, norm, scale, Constants, Error};
use crate::{FieldTotals, GravitationalField, LevitationalField, ParticleState, Vector3};

/// Both emitted fields are zero inside the source's dynamic hollow radius.
pub fn incident_fields(states: &[ParticleState], target: usize, c: &Constants)
    -> Result<FieldTotals, Error> {
    c.validate()?;
    let receiver = states.get(target).ok_or(Error::InvalidInput)?;
    receiver.validate().map_err(|_| Error::InvalidInput)?;
    let mut gravity = Vector3::ZERO;
    let mut levitation = Vector3::ZERO;
    for (i, source) in states.iter().enumerate() {
        if i == target {
            continue;
        }
        source.validate().map_err(|_| Error::InvalidInput)?;
        let radius = c.hollow_ratio * (source.pulse / source.mass);
        let d = add(receiver.position, scale(source.position, -1.0));
        let r = norm(d);
        if !radius.is_finite() || radius <= 0.0 || !r.is_finite() {
            return Err(Error::NonFinite);
        }
        if r < radius {
            continue;
        }
        let unit = scale(d, 1.0 / r);
        gravity = add(gravity, scale(unit, -c.c_g * source.mass / r / r));
        levitation = add(levitation, scale(unit, c.c_l * source.pulse / r / r / r));
    }
    if !gravity.is_finite() || !levitation.is_finite() {
        return Err(Error::NonFinite);
    }
    Ok(FieldTotals {
        gravitational: GravitationalField(gravity),
        levitational: LevitationalField(levitation),
    })
}
