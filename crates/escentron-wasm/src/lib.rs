use escentron_core::{ParticleState, Vector3, FieldTotals, GravitationalField, LevitationalField};
use escentron_core::theory_v3::{advance_into, energies, Constants, StepTrace, THEORY_VERSION};
use wasm_bindgen::prelude::*;

const PARTICLE_STRIDE: usize = 8;
const ENERGY_STRIDE: usize = 4;
const MAX_BATCH: u32 = 4096;

fn error(message: &str) -> JsValue {
    JsValue::from_str(message)
}

#[wasm_bindgen]
pub fn theory_version() -> String { THEORY_VERSION.to_owned() }

#[wasm_bindgen]
pub fn particle_stride() -> usize { PARTICLE_STRIDE }

#[wasm_bindgen]
pub fn energy_stride() -> usize { ENERGY_STRIDE }

#[wasm_bindgen]
pub struct Simulation {
    initial: Vec<ParticleState>,
    states: Vec<ParticleState>,
    next: Vec<ParticleState>,
    traces: Vec<StepTrace>,
    next_traces: Vec<StepTrace>,
    elapsed: f64,
    constants: Constants,
    dt: f64,
    tick: u32,
}

#[wasm_bindgen]
impl Simulation {
    /// Particle layout: x, y, z, vx, vy, vz, mass, pulse.
    /// Constants layout: kg, kl, kk, cg, cl, floor, kwg, kwl, hollow_ratio, cosmic_energy.
    #[wasm_bindgen(constructor)]
    pub fn new(particles: &[f64], parameters: &[f64], dt: f64) -> Result<Simulation, JsValue> {
        if parameters.len() != 10 || particles.is_empty()
            || !particles.len().is_multiple_of(PARTICLE_STRIDE) || !dt.is_finite() || dt <= 0.0 {
            return Err(error("Invalid simulation configuration"));
        }
        let c = Constants {
            k_g: parameters[0], k_l: parameters[1], k_k: parameters[2],
            c_g: parameters[3], c_l: parameters[4], energy_floor: parameters[5],
            k_wg: parameters[6], k_wl: parameters[7], hollow_ratio: parameters[8], cosmic_energy: parameters[9],
        };
        c.validate().map_err(|e| error(&format!("{e:?}")))?;
        let states: Vec<_> = particles.as_chunks::<PARTICLE_STRIDE>().0.iter().map(|p| ParticleState {
            position: Vector3::new(p[0], p[1], p[2]),
            velocity: Vector3::new(p[3], p[4], p[5]),
            mass: p[6], pulse: p[7],
        }).collect();
        for s in &states {
            energies(s, &c).map_err(|e| error(&format!("{e:?}")))?;
        }
        Ok(Self { initial: states.clone(), states, next: Vec::new(), traces: Vec::new(), next_traces: Vec::new(), elapsed: 0.0, constants: c, dt, tick: 0 })
    }

    /// Atomic batch: a failed step does not modify the visible state or tick.
    pub fn step(&mut self, count: u32) -> Result<(), JsValue> {
        if count > MAX_BATCH { return Err(error("Step batch exceeds 4096")); }
        let tick = self.tick.checked_add(count).ok_or_else(|| error("Tick overflow"))?;
        if count == 0 { return Ok(()); }
        let previous = self.states.clone();
        let previous_traces = self.traces.clone();
        for _ in 0..count {
            if let Err(e) = self.advance_cycle(self.dt, None) {
                self.states = previous;
                self.traces = previous_traces;
                return Err(e);
            }
        }
        self.tick = tick;
        self.elapsed += f64::from(count) * self.dt;
        Ok(())
    }

    /// Prescribed laboratory fields, six values per particle (gravity xyz, levitation xyz).
    /// Uses the exact same core cycle and double buffers, with a caller-selected time step.
    pub fn step_with_fields(&mut self, fields: &[f64], dt: f64) -> Result<(), JsValue> {
        if fields.len() != self.states.len() * 6 { return Err(error("Invalid field layout")); }
        let tick = self.tick.checked_add(1).ok_or_else(|| error("Tick overflow"))?;
        let input: Vec<_> = fields.as_chunks::<6>().0.iter().map(|f| FieldTotals {
            gravitational: GravitationalField(Vector3::new(f[0], f[1], f[2])),
            levitational: LevitationalField(Vector3::new(f[3], f[4], f[5])),
        }).collect();
        self.advance_cycle(dt, Some(&input))?;
        self.tick = tick;
        self.elapsed += dt;
        Ok(())
    }

    /// Last accepted cycle: ag.xyz, al.xyz, resultant.xyz, eta, alpha, acceleration.xyz.
    /// Empty before the first cycle or after reset.
    pub fn trace_snapshot(&self) -> Vec<f64> {
        self.traces.iter().flat_map(|t| [
            t.gravitational.x, t.gravitational.y, t.gravitational.z,
            t.levitational.x, t.levitational.y, t.levitational.z,
            t.resultant.x, t.resultant.y, t.resultant.z,
            t.eta, t.alpha, t.acceleration.x, t.acceleration.y, t.acceleration.z,
        ]).collect()
    }

    pub fn reset(&mut self) {
        self.states.clone_from(&self.initial);
        self.tick = 0;
        self.elapsed = 0.0;
        self.traces.clear();
    }

    pub fn tick(&self) -> u32 { self.tick }

    pub fn time(&self) -> f64 { self.elapsed }

    pub fn particle_count(&self) -> usize { self.states.len() }

    pub fn snapshot(&self) -> Vec<f64> {
        self.states.iter().flat_map(|s| [
            s.position.x, s.position.y, s.position.z,
            s.velocity.x, s.velocity.y, s.velocity.z, s.mass, s.pulse,
        ]).collect()
    }

    /// Energy layout: gravitational, kinetic, levitational, total.
    pub fn energy_snapshot(&self) -> Result<Vec<f64>, JsValue> {
        let mut output = Vec::with_capacity(self.states.len() * ENERGY_STRIDE);
        for s in &self.states {
            let e = energies(s, &self.constants).map_err(|e| error(&format!("{e:?}")))?;
            output.extend([e.gravitational, e.kinetic, e.levitational, e.total()]);
        }
        Ok(output)
    }
}

impl Simulation {
    fn advance_cycle(&mut self, dt: f64, fields: Option<&[FieldTotals]>) -> Result<(), JsValue> {
        advance_into(&self.states, &mut self.next, &mut self.next_traces, &self.constants, dt, fields)
            .map_err(|e| error(&format!("{e:?}")))?;
        std::mem::swap(&mut self.states, &mut self.next);
        std::mem::swap(&mut self.traces, &mut self.next_traces);
        Ok(())
    }
}
