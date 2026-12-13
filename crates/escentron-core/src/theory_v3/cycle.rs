//! All particles use the same pair of endpoint snapshots during each iteration.
use super::{energies, fields, midpoint, Constants, Error, StepTrace};
use crate::{FieldTotals, ParticleState};

const MAX_ITERATIONS: usize = 48;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 16.0 * f64::EPSILON * a.abs().max(b.abs()).max(1.0)
}

fn converged(a: &ParticleState, b: &ParticleState) -> bool {
    close(a.position.x, b.position.x)
        && close(a.position.y, b.position.y)
        && close(a.position.z, b.position.z)
        && close(a.velocity.x, b.velocity.x)
        && close(a.velocity.y, b.velocity.y)
        && close(a.velocity.z, b.velocity.z)
        && close(a.mass, b.mass)
        && close(a.pulse, b.pulse)
}

fn validate(states: &[ParticleState], c: &Constants, dt: f64) -> Result<(), Error> {
    c.validate()?;
    if !dt.is_finite() || dt <= 0.0 {
        return Err(Error::InvalidInput);
    }
    for state in states {
        energies(state, c)?;
    }
    Ok(())
}

pub fn advance(
    s: &ParticleState,
    fields: FieldTotals,
    c: &Constants,
    dt: f64,
) -> Result<ParticleState, Error> {
    advance_traced(s, fields, c, dt).map(|(state, _)| state)
}

pub fn advance_traced(
    s: &ParticleState,
    fields: FieldTotals,
    c: &Constants,
    dt: f64,
) -> Result<(ParticleState, StepTrace), Error> {
    solve_single(s, c, dt, |_| Ok(fields))
}

/// Laboratory control. Only the receiver evolves. Source velocities are ignored.
pub fn advance_with_fixed_sources(
    s: &ParticleState,
    sources: &[ParticleState],
    c: &Constants,
    dt: f64,
) -> Result<ParticleState, Error> {
    validate(sources, c, dt)?;
    solve_single(s, c, dt, |end| {
        fields::along_step(s, end, sources, sources, None, c)
    })
    .map(|(state, _)| state)
}

fn solve_single(
    s: &ParticleState,
    c: &Constants,
    dt: f64,
    field_at: impl Fn(&ParticleState) -> Result<FieldTotals, Error>,
) -> Result<(ParticleState, StepTrace), Error> {
    validate(std::slice::from_ref(s), c, dt)?;
    let mut end = *s;
    for _ in 0..MAX_ITERATIONS {
        let (next, trace) = midpoint::candidate(s, &end, field_at(&end)?, c, dt)?;
        if converged(&end, &next) {
            return Ok((next, trace));
        }
        end = next;
    }
    Err(Error::NoConvergence)
}

/// A successful call publishes one complete step. Prescribed fields stay
/// constant over the interval. The caller retains its inputs on failure.
pub fn advance_into(
    states: &[ParticleState],
    next: &mut Vec<ParticleState>,
    traces: &mut Vec<StepTrace>,
    c: &Constants,
    dt: f64,
    prescribed: Option<&[FieldTotals]>,
) -> Result<(), Error> {
    validate(states, c, dt)?;
    if let Some(input) = prescribed {
        if input.len() != states.len() {
            return Err(Error::InvalidInput);
        }
        next.clear();
        traces.clear();
        for (s, &fields) in states.iter().zip(input) {
            let (out, trace) = advance_traced(s, fields, c, dt)?;
            next.push(out);
            traces.push(trace);
        }
        return Ok(());
    }

    let mut end = states.to_vec();
    for _ in 0..MAX_ITERATIONS {
        next.clear();
        traces.clear();
        let mut done = true;
        for (i, s) in states.iter().enumerate() {
            let fields = fields::along_step(s, &end[i], states, &end, Some(i), c)?;
            let (out, trace) = midpoint::candidate(s, &end[i], fields, c, dt)?;
            done &= converged(&end[i], &out);
            next.push(out);
            traces.push(trace);
        }
        if done {
            return Ok(());
        }
        std::mem::swap(next, &mut end);
    }
    Err(Error::NoConvergence)
}
