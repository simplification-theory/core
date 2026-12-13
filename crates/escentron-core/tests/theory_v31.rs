//! Regression tests for direction-independent V3 response and symmetric sampling.
use escentron_core::theory_v3::{
    advance, advance_system, advance_traced, advance_with_fixed_sources, energies, Constants,
};
use escentron_core::{FieldTotals, GravitationalField, LevitationalField, ParticleState, Vector3};

fn constants() -> Constants {
    Constants {
        k_g: 1.0,
        k_l: 1.0,
        k_k: 1.0,
        c_g: 1.0,
        c_l: 1.0,
        energy_floor: 1e-10,
        k_wg: 1.0,
        k_wl: 1.0,
        hollow_ratio: 2e-5,
        cosmic_energy: 1.0,
    }
}

fn probe(x: f64, velocity: Vector3, mass: f64) -> ParticleState {
    ParticleState {
        position: Vector3::new(x, 0., 0.),
        velocity,
        mass,
        pulse: (1.0 - mass * mass - velocity.magnitude_squared()).sqrt(),
    }
}

fn fields(g: Vector3, l: Vector3) -> FieldTotals {
    FieldTotals {
        gravitational: GravitationalField(g),
        levitational: LevitationalField(l),
    }
}

fn reversed(s: ParticleState) -> ParticleState {
    let v = s.velocity;
    ParticleState {
        velocity: Vector3::new(-v.x, -v.y, -v.z),
        ..s
    }
}

fn mismatch(a: ParticleState, b: ParticleState) -> f64 {
    let distance = |v: Vector3, w: Vector3| (v.x - w.x).hypot(v.y - w.y).hypot(v.z - w.z);
    distance(a.position, b.position)
        .max(distance(a.velocity, b.velocity))
        .max((a.mass - b.mass).abs())
        .max((a.pulse - b.pulse).abs())
}

#[test]
fn same_projection_on_both_legs_of_an_oblique_step() {
    let c = constants();
    let f = fields(Vector3::new(0.8, 0., 0.), Vector3::new(0., 1., 0.));
    let s = probe(0., Vector3::new(0.6, 0., 0.), 0.4_f64.sqrt());
    let (t, out) = advance_traced(&s, f, &c, 0.1).unwrap();
    let (u, back) = advance_traced(&reversed(t), f, &c, 0.1).unwrap();
    assert!(mismatch(s, reversed(u)) < 1e-13);
    assert!((out.eta - back.eta).abs() < 1e-13);
    let g = 0.8 * (s.mass + t.mass) / 2.;
    let l = (s.pulse + t.pulse) / 2.;
    assert!((out.eta - g * g / (g * g + l * l)).abs() < 1e-13);
    let dk = t.velocity.magnitude_squared() - s.velocity.magnitude_squared();
    assert!((s.mass * s.mass - t.mass * t.mass - out.eta * dk).abs() < 1e-13);
}

#[test]
fn moving_sources_retrace_every_step_and_ignore_particle_order() {
    let c = constants();
    let mut states = vec![
        probe(-1.3, Vector3::new(0.1, 0.12, 0.), 0.7),
        probe(0.2, Vector3::new(0.05, 0.1, -0.05), 0.6),
        probe(2.4, Vector3::new(-0.2, -0.2, 0.1), 0.8),
    ];
    let mut path = Vec::new();
    for _ in 0..100 {
        path.push(states.clone());
        let next = advance_system(&states, &c, 0.002).unwrap();
        states.reverse();
        let other = advance_system(&states, &c, 0.002).unwrap();
        for (a, b) in next.iter().zip(other.iter().rev()) {
            assert!(mismatch(*a, *b) < 1e-13);
        }
        states = next;
    }
    states = states.into_iter().map(reversed).collect();
    for expected in path.iter().rev() {
        states = advance_system(&states, &c, 0.002).unwrap();
        for (a, b) in states.iter().zip(expected) {
            assert!(mismatch(reversed(*a), *b) < 1e-12);
        }
    }
}

// Locate an observed crossing by shortening only the measurement step.
fn crossing(
    step: impl Fn(f64) -> ParticleState,
    dt: f64,
    reached: impl Fn(ParticleState) -> bool,
) -> ParticleState {
    let (mut lo, mut hi) = (0., dt);
    for _ in 0..50 {
        let mid = (lo + hi) * 0.5;
        if reached(step(mid)) {
            hi = mid
        } else {
            lo = mid
        }
    }
    step(hi)
}

fn incoming(angle: f64, x: f64) -> ParticleState {
    let speed = (1.0_f64 - 1e-10 - 0.01).sqrt();
    ParticleState {
        position: Vector3::new(x, 0., 0.),
        mass: 1e-5,
        pulse: 0.1,
        velocity: Vector3::new(-speed * angle.cos(), speed * angle.sin(), 0.),
    }
}

#[test]
fn fixed_source_recovers_pulse_and_speed_at_original_radius() {
    let c = constants();
    let unit = std::f64::consts::FRAC_1_SQRT_2;
    let sources = [ParticleState {
        position: Vector3::ZERO,
        velocity: Vector3::ZERO,
        mass: unit,
        pulse: unit,
    }];
    let dt = 0.001;
    let initial = incoming(0., 3.);
    let mut s = initial;
    let mut turn = None;
    for _ in 0..10000 {
        let step = |h| advance_with_fixed_sources(&s, &sources, &c, h).unwrap();
        let t = step(dt);
        assert!((energies(&t, &c).unwrap().total() - 1.).abs() < 1e-10);
        if s.velocity.x < 0. && t.velocity.x >= 0. {
            turn = Some(crossing(step, dt, |q| q.velocity.x >= 0.));
        }
        if t.position.x >= 3. {
            let at_rest: ParticleState = turn.unwrap();
            let out = crossing(step, dt, |q| q.position.x >= 3.);
            let dk = out.velocity.magnitude_squared() - initial.velocity.magnitude_squared();
            println!(
                "turn {:.15}, delta K {dk:e}, delta pulse {:e}",
                at_rest.position.x,
                out.pulse - initial.pulse
            );
            assert!((at_rest.position.x - 0.6135103836991669).abs() < 1e-8);
            assert!((at_rest.pulse - 0.99999999995).abs() < 1e-10);
            assert!((out.pulse - initial.pulse).abs() < 1e-9);
            assert!(dk.abs() < 1e-9);
            assert_eq!(out.mass, initial.mass);
            return;
        }
        s = t;
    }
    panic!("missing return")
}

#[test]
fn gravity_turns_at_zero_velocity_without_a_direction_switch() {
    let c = constants();
    let f = fields(Vector3::new(-1., 0., 0.), Vector3::ZERO);
    let apex = probe(0., Vector3::ZERO, 0.8);
    let down = advance(&apex, f, &c, 0.01).unwrap();
    assert!(down.velocity.x < 0.);
    let up = advance(&reversed(down), f, &c, 0.01).unwrap();
    assert!(mismatch(up, apex) < 1e-13);
    let through = advance(&reversed(down), f, &c, 0.02).unwrap();
    assert!(through.velocity.x < 0.);
    assert_eq!(apex.pulse, through.pulse);
}

#[test]
fn plane_reflects_six_angles_without_a_rebound_command() {
    let c = constants();
    let dt = 1e-5;
    let a = std::f64::consts::PI * std::f64::consts::FRAC_1_SQRT_2;
    for angle in [0_f64, 15., 30., 45., 60., 75.] {
        let initial = incoming(angle.to_radians(), 1.);
        let mut s = initial;
        for _ in 0..300_000 {
            assert!(s.position.x > 0.);
            let f = fields(
                Vector3::new(-2. * a, 0., 0.),
                Vector3::new(a / s.position.x, 0., 0.),
            );
            let step = |h| advance(&s, f, &c, h).unwrap();
            let t = step(dt);
            if t.position.x >= 1. {
                s = crossing(step, dt, |q| q.position.x >= 1.);
                break;
            }
            s = t;
        }
        assert!(s.position.x >= 1. && s.velocity.x > 0.);
        assert_eq!(s.velocity.y, initial.velocity.y);
        assert_eq!(s.mass, initial.mass);
        let outgoing = s.velocity.y.atan2(s.velocity.x).to_degrees();
        println!("angle {angle}, outgoing {outgoing}");
        assert!((angle - outgoing).abs() < 5e-5);
        assert!((s.velocity.x + initial.velocity.x).abs() < 2e-6);
    }
}

#[test]
fn thousand_smooth_reversals_with_two_fields() {
    // Deterministic portable samples, with room in both reservoirs.
    let mut seed = 42_u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        2.0 * ((seed >> 11) as f64 / (1_u64 << 53) as f64) - 1.0
    };
    let c = constants();
    let mut worst = 0_f64;
    for _ in 0..1000 {
        let v = Vector3::new(0.3 * draw(), 0.3 * draw(), 0.3 * draw());
        let s = probe(0., v, 0.55 + 0.15 * draw());
        let f = fields(
            Vector3::new(draw(), draw(), draw()),
            Vector3::new(draw(), draw(), draw()),
        );
        let t = advance(&s, f, &c, 0.02).unwrap();
        let back = advance(&reversed(t), f, &c, 0.02).unwrap();
        worst = worst.max(mismatch(s, reversed(back)));
    }
    println!("maximum state mismatch {worst:e}");
    assert!(worst < 1e-12);
}

#[test]
fn a_floor_limits_the_coupled_transfer_and_keeps_energy() {
    let c = constants();
    let s = incoming(0., 3.);
    let f = fields(Vector3::new(-1., 0., 0.), Vector3::ZERO);
    let (a, t) = advance_traced(&s, f, &c, 0.001).unwrap();
    let (b, u) = advance_traced(&reversed(s), f, &c, 0.001).unwrap();
    assert!(t.alpha < 1e-10);
    assert_eq!(u.alpha, 1.);
    assert!(b.mass > s.mass);
    for state in [a, b] {
        assert!((energies(&state, &c).unwrap().total() - 1.).abs() < 1e-13);
    }
}
