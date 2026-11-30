# Browser interface — alpha.7

The escentron-wasm crate is an adapter only. All physics is delegated to theory_alpha7::advance_system. No Three.js or rendering logic belongs here.

Build: wasm-pack build crates/escentron-wasm --target web --release --out-dir ../../artifacts/wasm

Initialize the generated JavaScript module with its corresponding .wasm file. Construct Simulation(particles, parameters, dt) using Float64Array values. Particle stride: x,y,z,vx,vy,vz,mass,pulse. Parameter order: kg,kl,kk,cg,cl,energy_floor,kwg,kwl,reference_dt. All values use model units, not calibrated SI units.

Call step(count) with 0–4096 fixed steps; snapshot() returns a copied Float64Array of particle states. energy_snapshot() returns gravitational, kinetic, levitational, total per particle. tick(), time(), particle_count(), reset() and free() manage the simulation lifecycle. The viewer must stop and report errors, not invent collisions or discard failed steps. Batches are atomic.

Pin the exact compiled module and configuration with every established experiment. The public viewer will not expose parameter editing. The adapter does not yet implement the website viewer. CI builds the browser module and tests it in Node before uploading the artifact. The spatial integrator is inherited from alpha.7 and remains provisional.
