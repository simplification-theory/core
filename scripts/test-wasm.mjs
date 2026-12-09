import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { Simulation, theory_version } from "../artifacts/wasm/escentron_wasm.js";

await init({ module_or_path: await readFile(new URL("../artifacts/wasm/escentron_wasm_bg.wasm", import.meta.url)) });
assert.equal(theory_version(), "3.0");
const initial = new Float64Array([-5,0,0,0,0,0,2,3,5,0,0,0,0,0,2,3]);
const constants = new Float64Array([1,1,1,1,1,1e-6,1,1,2e-5,13]);
const sim = new Simulation(initial, constants, 0.001);
try {
  assert.equal(sim.particle_count(), 2);
  sim.step(100);
  assert.equal(sim.tick(), 100);
  assert(sim.snapshot()[0] > -5);
  for (const i of [3,7]) assert(Math.abs(sim.energy_snapshot()[i] - 13) < 1e-10);
  const before = sim.snapshot();
  assert.throws(() => sim.step(4097));
  assert.deepEqual(sim.snapshot(), before);
  assert.equal(sim.tick(), 100);
  sim.reset();
  assert.deepEqual(sim.snapshot(), initial);
  const coincident = new Float64Array(initial);
  coincident[8] = coincident[0];
  const hollow = new Simulation(coincident, constants, 0.001);
  try {
    hollow.step(100);
    assert.equal(hollow.tick(), 100);
    assert.deepEqual(hollow.snapshot(), coincident);
  } finally { hollow.free(); }
  assert.throws(() => new Simulation(initial, constants, 0), /Invalid simulation configuration/);
  assert.throws(() => new Simulation(initial, constants.slice(0, 9), 0.001), /Invalid simulation configuration/);
  const unequal = new Float64Array(initial);
  unequal[14] = 1;
  assert.throws(() => new Simulation(unequal, constants, 0.001), /EnergyMismatch/);
  const depleted = new Float64Array(initial);
  depleted[6] = 1e-5;
  assert.throws(() => new Simulation(depleted, constants, 0.001), /ReservoirFloor/);
} finally { sim.free(); }
console.log("WebAssembly interface smoke tests passed");
