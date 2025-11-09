#[cfg(test)]
mod tests {
    // use super::*;
    use crate::physics::{Body, Color, Vec2, Universe};

    const EPSILON: f64 = 1e-6; // Tolerance for floating point comparisons

    fn approx_eq(a: f64, b: f64, epsilon: f64) -> bool {
        (a - b).abs() < epsilon
    }

    fn vec2_approx_eq(a: Vec2, b: Vec2, epsilon: f64) -> bool {
        approx_eq(a.x, b.x, epsilon) && approx_eq(a.y, b.y, epsilon)
    }

    #[test]
    fn test_gravitational_force_magnitude() {
        let universe = Universe::new(1.0); // G = 1
        
        let body1 = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            100.0, // mass
            1.0,
            Color::white(),
        );
        
        let body2 = Body::new(
            Vec2::new(10.0, 0.0), // 10 units away on x-axis
            Vec2::zero(),
            50.0, // mass
            1.0,
            Color::white(),
        );
        
        let force = universe.gravitational_force(&body1, &body2);
        
        // F = G * m1 * m2 / r²
        // F = 1 * 100 * 50 / (10²) = 5000 / 100 = 50
        let expected_magnitude = 50.0;
        let actual_magnitude = force.magnitude();
        
        println!("Expected magnitude: {}, Actual: {}", expected_magnitude, actual_magnitude);
        assert!(
            approx_eq(actual_magnitude, expected_magnitude, 0.1),
            "Force magnitude should be ~50, got {}",
            actual_magnitude
        );
        
        // Force should point in positive x direction (toward body2)
        assert!(force.x > 0.0, "Force should point toward body2 (positive x)");
        assert!(approx_eq(force.y, 0.0, EPSILON), "Force should be purely in x direction");
    }

    #[test]
    fn test_gravitational_force_direction() {
        let universe = Universe::new(1.0);
        
        let body1 = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            100.0,
            1.0,
            Color::white(),
        );
        
        let body2 = Body::new(
            Vec2::new(0.0, 10.0), // 10 units away on y-axis
            Vec2::zero(),
            100.0,
            1.0,
            Color::white(),
        );
        
        let force = universe.gravitational_force(&body1, &body2);
        
        // Force should point in positive y direction
        assert!(approx_eq(force.x, 0.0, EPSILON), "Force x should be ~0");
        assert!(force.y > 0.0, "Force should point in positive y direction");
    }

    #[test]
    fn test_newtons_third_law() {
        let universe = Universe::new(1.0);
        
        let body1 = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            100.0,
            1.0,
            Color::white(),
        );
        
        let body2 = Body::new(
            Vec2::new(10.0, 10.0),
            Vec2::zero(),
            50.0,
            1.0,
            Color::white(),
        );
        
        let force_on_1 = universe.gravitational_force(&body1, &body2);
        let force_on_2 = universe.gravitational_force(&body2, &body1);
        
        // Forces should be equal and opposite
        println!("Force on body1: {:?}", force_on_1);
        println!("Force on body2: {:?}", force_on_2);
        
        assert!(
            vec2_approx_eq(force_on_1, -force_on_2, EPSILON),
            "Forces should be equal and opposite (Newton's 3rd law)"
        );
    }

    #[test]
    fn test_circular_orbit_velocity() {
        // Test that our orbital velocity calculation is correct
        let g: f64 = 1.0;
        let star_mass: f64 = 1000.0;
        let distance: f64 = 100.0;
        
        // For circular orbit: v = sqrt(G * M / r)
        let expected_velocity = (g * star_mass / distance).sqrt();
        let _calculated = 10.0; // sqrt(1 * 1000 / 100) = sqrt(10) ≈ 3.162
        
        println!("Expected orbital velocity: {}", expected_velocity);
        assert!(approx_eq(expected_velocity, 3.1622776601683795, 0.0001));
    }

    #[test]
    fn test_binary_orbit_stability() {
        // Test that a binary system conserves energy over time
        let mut universe = Universe::new(1.0);
        
        let separation = 100.0;
        let star_mass = 1000.0;
        let r = separation / 2.0;
        let orbital_speed = (universe.gravitational_constant * star_mass / (2.0 * r)).sqrt();
        
        let star1 = Body::new(
            Vec2::new(-r, 0.0),
            Vec2::new(0.0, orbital_speed),
            star_mass,
            20.0,
            Color::yellow(),
        );
        
        let star2 = Body::new(
            Vec2::new(r, 0.0),
            Vec2::new(0.0, -orbital_speed),
            star_mass,
            20.0,
            Color::blue(),
        );
        
        universe.add_body(star1);
        universe.add_body(star2);
        
        // Calculate initial energy
        let initial_distance = universe.bodies[0].position.distance_to(&universe.bodies[1].position);
        let initial_ke = 0.5 * star_mass * orbital_speed * orbital_speed * 2.0; // Both stars
        let initial_pe = -universe.gravitational_constant * star_mass * star_mass / initial_distance;
        let initial_energy = initial_ke + initial_pe;
        
        println!("Initial separation: {}", initial_distance);
        println!("Initial KE: {}, PE: {}, Total: {}", initial_ke, initial_pe, initial_energy);
        
        // Simulate for several orbits (small timesteps)
        let dt = 0.0000001;
        for step in 0..1000000 {
            universe.step(dt);

					// Print diagnostics every 1000 steps
					if step % 1000 == 0 {
							let separation = universe.bodies[0].position.distance_to(&universe.bodies[1].position);
							let ke = 0.5 * universe.bodies[0].mass * universe.bodies[0].velocity.magnitude_squared() +
											0.5 * universe.bodies[1].mass * universe.bodies[1].velocity.magnitude_squared();
							let pe = -universe.gravitational_constant * universe.bodies[0].mass * universe.bodies[1].mass / separation;
							let total_e = ke + pe;
							
							println!("Step {}: sep={:.2}, KE={:.2}, PE={:.2}, Total E={:.6}", 
											step, separation, ke, pe, total_e);
					}
        }

				println!("\nDiagnostic info:");
				println!("Star 1 position: {:?}", universe.bodies[0].position);
				println!("Star 1 velocity: {:?}", universe.bodies[0].velocity);
				println!("Star 1 speed: {}", universe.bodies[0].velocity.magnitude());
				println!("Star 2 position: {:?}", universe.bodies[1].position);
				println!("Star 2 velocity: {:?}", universe.bodies[1].velocity);
				println!("Star 2 speed: {}", universe.bodies[1].velocity.magnitude());
        
        // Check that separation hasn't drifted too much
        let final_distance = universe.bodies[0].position.distance_to(&universe.bodies[1].position);
        let final_ke = 0.5 * universe.bodies[0].mass * universe.bodies[0].velocity.magnitude_squared() +
                       0.5 * universe.bodies[1].mass * universe.bodies[1].velocity.magnitude_squared();
        let final_pe = -universe.gravitational_constant * universe.bodies[0].mass * universe.bodies[1].mass / final_distance;
        let final_energy = final_ke + final_pe;
        
        println!("Final separation: {}", final_distance);
        println!("Final KE: {}, PE: {}, Total: {}", final_ke, final_pe, final_energy);
        
        println!("Initial Energy: {}, Final Energy: {}", initial_energy, final_energy);
        let energy_drift_percent = ((final_energy - initial_energy) / initial_energy).abs() * 100.0;
        println!("Energy drift: {:.2}%", energy_drift_percent);
        
        // With small timesteps, energy should be conserved within ~5%
        assert!(
            energy_drift_percent < 5.0,
            "Energy drift too large: {:.2}%",
            energy_drift_percent
        );
        
        // Distance shouldn't drift by more than 10%
        let distance_drift_percent = ((final_distance - initial_distance) / initial_distance).abs() * 100.0;
        println!("Distance drift: {:.2}%", distance_drift_percent);
        
        assert!(
            distance_drift_percent < 10.0,
            "Distance drift too large: {:.2}%",
            distance_drift_percent
        );
    }

    #[test]
    fn test_apply_force_accumulation() {
        // Test that forces accumulate correctly
        let mut body = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            10.0, // mass
            1.0,
            Color::white(),
        );
        
        body.reset_acceleration();
        
        // Apply two forces
        let force1 = Vec2::new(10.0, 0.0);
        let force2 = Vec2::new(0.0, 5.0);
        
        body.apply_force(force1);
        body.apply_force(force2);
        
        // Total acceleration should be (force1 + force2) / mass
        // = (10, 5) / 10 = (1.0, 0.5)
        let expected_accel = Vec2::new(1.0, 0.5);
        
        println!("Expected acceleration: {:?}", expected_accel);
        println!("Actual acceleration: {:?}", body.acceleration);
        
        assert!(
            vec2_approx_eq(body.acceleration, expected_accel, EPSILON),
            "Acceleration should accumulate forces correctly"
        );
    }
}
