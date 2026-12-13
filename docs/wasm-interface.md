# Browser interface for 3.1-alpha.1

The Rust crates use Cargo version 3.1.0-alpha.1. The browser function theory_version() returns 3.1-alpha.1. Simulation uses the same V3 solver as the native core. The 3.0 array layouts are unchanged.

    wasm-pack build crates/escentron-wasm --target web --release --out-dir ../../artifacts/wasm
    node scripts/test-wasm.mjs

Initialize the generated JavaScript with its matching WebAssembly binary. Construct Simulation(particles, parameters, dt) with Float64Array inputs and a positive step in model units.

| Data | Order |
|---|---|
| Particle | x, y, z, vx, vy, vz, mass, pulse |
| Parameters | kg, kl, kk, cg, cl, energy_floor, kwg, kwl, hollow_ratio, cosmic_energy |
| Energy | gravitational, kinetic, levitational, total |
| Prescribed field | gravity xyz, levitation xyz per particle |
| Trace | gravitational response xyz, levitational response xyz, resultant xyz, gravitational share, common floor factor, applied acceleration xyz |

- step(count) accepts 0 through 4096 steps. Sources and receivers evolve together. A failed batch preserves the visible state, trace, tick and elapsed time.
- step_with_fields(fields, dt) holds each supplied field vector constant for one step. The receiver weights and shares still converge together. The caller chooses how to sample any external spatial field.
- snapshot(), energy_snapshot() and trace_snapshot() return copies. The trace describes the last accepted step and is empty before the first step or after reset().
- tick(), time(), particle_count(), reset() and free() manage the simulation lifecycle.

NoConvergence means the endpoint iteration did not settle. Keep the last accepted state and use a smaller step. See [the numerical criteria](v3-core.md). No viewer deployment is part of this alpha.
