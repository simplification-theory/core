use escentron_core::{FieldTotals, GravitationalField, LevitationalField, ParticleState, Vector3};
use escentron_core::theory_alpha7::{advance, advance_system, energies, Constants, WorkVectors};

fn constants() -> Constants {
    Constants { k_g: 1.0, k_l: 1.0, k_k: 1.0, c_g: 1.0, c_l: 1.0,
        energy_floor: 1e-6, k_wg: 1.0, k_wl: 1.0, reference_dt: 1.0 }
}
fn particle() -> ParticleState {
    ParticleState { position: Vector3::ZERO, velocity: Vector3::ZERO, mass: 2.0, pulse: 3.0 }
}
fn field(g: f64, l: f64) -> FieldTotals {
    FieldTotals { gravitational: GravitationalField(Vector3::new(g, 0.0, 0.0)),
        levitational: LevitationalField(Vector3::new(l, 0.0, 0.0)) }
}
fn close(a: f64, b: f64) { assert!((a-b).abs() < 1e-10, "{a} != {b}"); }

#[test]
fn quadratic_energy() {
    let mut s = particle();
    s.velocity = Vector3::new(3.0, 4.0, 0.0);
    let e = energies(&s, &constants()).unwrap();
    close(e.gravitational, 4.0);
    close(e.levitational, 9.0);
    close(e.kinetic, 25.0);
}

#[test]
fn direct_work_independent_of_cosmic_energy() {
    let mut c = constants();
    c.k_wg = 2.0; c.k_wl = 4.0; c.reference_dt = 0.5;
    let mut s = particle();
    let w = WorkVectors::from_fields(&s, field(3.0, -2.0), &c, 0.25).unwrap();
    close(w.gravitational.x, 6.0);
    close(w.levitational.x, -12.0);
    s.velocity = Vector3::new(9.0, 0.0, 0.0);
    assert_eq!(w, WorkVectors::from_fields(&s, field(3.0, -2.0), &c, 0.25).unwrap());
}

#[test]
fn cancellation_before_allocation_and_velocity_recovery() {
    let c = constants();
    let s = particle();
    let n = advance(&s, field(3.0, -1.0), &c, 1.0).unwrap();
    close(n.velocity.x, 3.0_f64.sqrt());
    close(n.mass, 1.0);
    close(n.pulse, 3.0);
    close(energies(&n, &c).unwrap().total(), 13.0);
}

#[test]
fn aligned_shares_and_braking() {
    let c = constants();
    let s = particle();
    let n = advance(&s, field(1.0, 1.0), &c, 0.5).unwrap();
    close(n.mass * n.mass, 3.0);
    close(n.pulse * n.pulse, 7.5);
    close(n.velocity.x * n.velocity.x, 2.5);
    let back = advance(&n, field(-1.0, 0.0), &c, 0.1).unwrap();
    assert!(back.mass > n.mass && back.velocity.x < n.velocity.x);
    close(back.pulse, n.pulse);
    close(energies(&back, &c).unwrap().total(), 13.0);
}

#[test]
fn floor_and_replenishment() {
    let c = constants();
    let s = advance(&particle(), field(100.0, 0.0), &c, 1.0).unwrap();
    close(energies(&s, &c).unwrap().gravitational, c.energy_floor);
    let held = advance(&s, field(100.0, 0.0), &c, 1.0).unwrap();
    close(held.velocity.x, s.velocity.x);
    let back = advance(&held, field(-100.0, 0.0), &c, 1.0).unwrap();
    assert!(back.mass > held.mass);
    close(energies(&back, &c).unwrap().total(), 13.0);
}

#[test]
fn exact_cancellation_and_free_motion() {
    let c = constants();
    let mut s = particle();
    assert_eq!(advance(&s, field(3.0, -2.0), &c, 1.0).unwrap(), s);
    s.velocity = Vector3::new(1.0, 0.0, 0.0);
    let n = advance(&s, FieldTotals::ZERO, &c, 0.5).unwrap();
    assert_eq!(n.velocity, s.velocity);
    close(n.position.x, 0.5);
}

#[test]
fn two_particles_conserve_individual_energy() {
    let c = constants();
    let mut a = particle();
    a.position.x = -5.0;
    let mut b = particle();
    b.position.x = 5.0;
    let mut states = vec![a, b];
    for _ in 0..1000 {
        states = advance_system(&states, &c, 0.001).unwrap();
        for s in &states { close(energies(s, &c).unwrap().total(), 13.0); }
        close(states[0].position.x + states[1].position.x, 0.0);
    }
    assert!(states[0].position.x > -5.0);
}
