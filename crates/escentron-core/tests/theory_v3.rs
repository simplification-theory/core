use escentron_core::{ParticleState, Vector3, FieldTotals, GravitationalField, LevitationalField};
use escentron_core::theory_v3::{advance, advance_system, energies, incident_fields, Constants, Error};

fn constants() -> Constants {
    Constants { k_g: 1.0, k_l: 1.0, k_k: 1.0, c_g: 1.0, c_l: 1.0,
        energy_floor: 1e-10, k_wg: 1.0, k_wl: 1.0, hollow_ratio: 2e-5,
        cosmic_energy: 2.0 }
}
fn state(x: f64) -> ParticleState {
    ParticleState { position: Vector3::new(x, 0.0, 0.0), velocity: Vector3::ZERO,
        mass: 1.0, pulse: 1.0 }
}
fn fields(g: Vector3, l: Vector3) -> FieldTotals {
    FieldTotals { gravitational: GravitationalField(g), levitational: LevitationalField(l) }
}
#[test]
fn neutral_pair_stays_exactly_at_rest() {
    let c = constants();
    let initial = vec![state(0.0), state(1.0)];
    let mut s = initial.clone();
    for _ in 0..100_000 {
        s = advance_system(&s, &c, 0.01).unwrap();
    }
    assert_eq!(s, initial);
}
#[test]
fn complementary_particles_must_share_cosmic_energy() {
    let c = constants();
    let mut moving = state(1.0);
    moving.velocity.x = 0.5;
    assert!(matches!(energies(&moving, &c), Err(Error::EnergyMismatch)));
    moving.mass = (0.875_f64).sqrt();
    moving.pulse = moving.mass;
    assert!(energies(&moving, &c).is_ok());
}
#[test]
fn restoring_response_on_both_sides() {
    let c = constants();
    for (r, sign) in [(0.9, -1.0), (1.1, 1.0)] {
        let s = advance_system(&[state(0.0), state(r)], &c, 0.001).unwrap();
        assert!(s[0].velocity.x * sign > 0.0);
        assert_eq!(s[0].velocity.x, -s[1].velocity.x);
    }
}
#[test]
fn oblique_fields_preserve_energy_and_transverse_velocity() {
    let c = constants();
    let mut s = state(0.0);
    s.velocity.z = 0.5;
    s.mass = (0.75_f64).sqrt();
    let f = fields(Vector3::new(1.0, 2.0, 0.0), Vector3::new(-0.2, 1.0, 0.0));
    let next = advance(&s, f, &c, 0.1).unwrap();
    assert_eq!(next.velocity.z, s.velocity.z);
    assert!((energies(&next, &c).unwrap().total() - 2.0).abs() < 1e-13);
    assert_ne!(next.mass, s.mass);
    assert_ne!(next.pulse, s.pulse);
}
#[test]
fn strong_field_saturates_without_energy_loss() {
    let c = constants();
    let next = advance(&state(0.0), fields(Vector3::new(100.0, 0.0, 0.0), Vector3::ZERO),
        &c, 1.0).unwrap();
    assert!((1e-5..1.0001e-5).contains(&next.mass));
    assert_eq!(next.pulse, 1.0);
    assert!((energies(&next, &c).unwrap().total() - 2.0).abs() < 1e-13);
}
#[test]
fn hollow_is_source_specific_and_dynamic() {
    let mut c = constants();
    c.cosmic_energy = 0.9802;
    let a = ParticleState { mass: 0.99, pulse: 0.01, ..state(0.0) };
    let b = ParticleState { mass: 0.01, pulse: 0.99, ..state(0.001) };
    let f = incident_fields(&[a, b], 0, &c).unwrap();
    assert_eq!(f.gravitational.0, Vector3::ZERO);
    assert_ne!(incident_fields(&[a, b], 1, &c).unwrap().gravitational.0, Vector3::ZERO);
    let s = advance_system(&[a, b], &c, 1e-9).unwrap();
    assert_eq!(s[0], a);
    assert!(energies(&s[1], &c).is_ok());
}
#[test]
fn free_motion_and_cancellation_ignore_previous_direction() {
    let c = constants();
    let mut s = state(0.0);
    s.velocity.y = 0.5;
    s.mass = (0.75_f64).sqrt();
    let n = advance(&s, fields(Vector3::ZERO, Vector3::ZERO), &c, 0.25).unwrap();
    assert_eq!(n.velocity, s.velocity);
    assert_eq!(n.position.y, 0.125);
    let n = advance(&state(0.0), fields(Vector3::new(2.0, 0.0, 0.0),
        Vector3::new(-2.0, 0.0, 0.0)), &c, 1.0).unwrap();
    assert_eq!(n, state(0.0));
}
