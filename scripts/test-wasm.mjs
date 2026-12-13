import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { Simulation, theory_version } from "../artifacts/wasm/escentron_wasm.js";

await init({ module_or_path: await readFile(new URL("../artifacts/wasm/escentron_wasm_bg.wasm", import.meta.url)) });
assert.equal(theory_version(), "3.1-alpha.1");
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

const lab = new Simulation(new Float64Array([0,0,0,0,0,0,1,1]), new Float64Array([1,1,1,1,1,1e-4,1,1,2e-5,2]), .01);
try {
  lab.step_with_fields(new Float64Array([1,0,0,-1,0,0]), .01);
  assert.deepEqual([...lab.snapshot()], [0,0,0,0,0,0,1,1]);
  assert.equal(lab.trace_snapshot()[11],0);
  lab.step_with_fields(new Float64Array([1,0,0,0,.5,0]), .01);
  assert(lab.snapshot()[3]>0);
  assert(Math.abs(lab.energy_snapshot()[3]-2)<1e-12);
  assert.equal(lab.trace_snapshot().length,14);
  const old=lab.snapshot();
  assert.throws(()=>lab.step_with_fields(new Float64Array([NaN,0,0,0,0,0]),.01));
  assert.deepEqual(lab.snapshot(),old);
  assert.equal(lab.tick(),2);
  lab.reset();
  assert.equal(lab.trace_snapshot().length,0);
} finally { lab.free(); }

// Both legs use the same midpoint projection, including the receiver weights.
const start = new Float64Array([0,0,0,.6,0,0,Math.sqrt(.4),Math.sqrt(.24)]);
const config = new Float64Array([1,1,1,1,1,1e-10,1,1,2e-5,1]);
const crossed = new Float64Array([.8,0,0,0,1,0]);
function reverseStep(state) {
  const instance = new Simulation(state, config, .1);
  try {
    instance.step_with_fields(crossed, .1);
    const out = instance.snapshot();
    for (let k = 3; k < 6; k++) out[k] *= -1;
    return { state: out, eta: instance.trace_snapshot()[9] };
  } finally { instance.free(); }
}
const outward = reverseStep(start);
const returning = reverseStep(outward.state);
assert(Math.abs(outward.eta - returning.eta) < 1e-13);
assert(returning.state.every((x, i) => Math.abs(x - start[i]) < 1e-13));

// Reject unresolved large steps without publishing any part of the batch.
const pair = new Float64Array([0,0,0,0,0,0,1,1,.5,0,0,0,0,0,1,1]);
const stiff = new Simulation(pair, new Float64Array([1,1,1,1,1,1e-10,1,1,2e-5,2]), .4);
try {
  assert.throws(() => stiff.step(3), /NoConvergence/);
  assert.deepEqual(stiff.snapshot(), pair);
  assert.equal(stiff.tick(), 0);
  assert.equal(stiff.time(), 0);
  assert.equal(stiff.trace_snapshot().length, 0);
} finally { stiff.free(); }
console.log("WebAssembly reversal and rollback checks passed");
