use escentron_wasm::{Simulation, theory_version, particle_stride, energy_stride};

#[test]
fn free_motion_and_reset() {
    let initial = [0.,0.,0.,1.,0.,0.,2.,3.];
    let constants = [1.,1.,1.,1.,1.,1e-6,1.,1.,2e-5,14.];
    let mut s = Simulation::new(&initial, &constants, 0.125).unwrap();
    assert_eq!(theory_version(), "3.1-alpha.1");
    assert_eq!(particle_stride(), 8);
    assert_eq!(energy_stride(), 4);
    s.step(8).unwrap();
    assert_eq!(s.tick(), 8);
    assert_eq!(s.time(), 1.);
    assert_eq!(s.snapshot()[0], 1.);
    assert_eq!(s.energy_snapshot().unwrap(), vec![4.,1.,9.,14.]);
    s.reset();
    assert_eq!(s.snapshot(), initial);
    assert_eq!(s.tick(), 0);
}

#[test]
fn two_particle_batch_matches_individual_steps() {
    let initial = [-5.,0.,0.,0.,0.,0.,2.,3.,5.,0.,0.,0.,0.,0.,2.,3.];
    let constants = [1.,1.,1.,1.,1.,1e-6,1.,1.,2e-5,13.];
    let mut a = Simulation::new(&initial, &constants, 0.001).unwrap();
    let mut b = Simulation::new(&initial, &constants, 0.001).unwrap();
    a.step(100).unwrap();
    for _ in 0..100 { b.step(1).unwrap(); }
    assert_eq!(a.snapshot(), b.snapshot());
    assert!(a.snapshot()[0] > -5.);
    for e in a.energy_snapshot().unwrap().as_chunks::<4>().0 {
        assert!((e[3] - 13.).abs() < 1e-10);
    }
}

#[test]
fn coincident_particles_remain_at_rest_inside_hollow_radius() {
    let initial = [0.,0.,0.,0.,0.,0.,1.,1.,0.,0.,0.,0.,0.,0.,1.,1.];
    let constants = [1.,1.,1.,1.,1.,1e-6,1.,1.,2e-5,2.];
    let mut s = Simulation::new(&initial, &constants, 0.001).unwrap();
    s.step(100).unwrap();
    assert_eq!(s.snapshot(), initial);
    assert_eq!(s.tick(), 100);
    assert_eq!(s.energy_snapshot().unwrap(), vec![1.,0.,1.,2.,1.,0.,1.,2.]);
}
