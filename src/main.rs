mod physics;
mod rendering;

use physics::{Body, Color, Universe, Vec2};
use rendering::Renderer;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::{Duration, Instant};
use rand::Rng;

const TARGET_FPS: u64 = 60;
const FRAME_TIME: Duration = Duration::from_micros(1_000_000 / TARGET_FPS);
const SIMULATION_SPEED: f64 = 10.0; // real-time

fn main() -> Result<(), String> {
  let sdl_context = sdl2::init()?;
  let video_subsystem = sdl_context.video()?;

  let window = video_subsystem
      // .window("Physics Simulation", 1200, 1024)
      .window("Physics Simulation", 800, 600)
      // .resizable()
      .build()
      .map_err(|e| e.to_string())?;

  let canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

  let mut universe = Universe::new(1.0);

  let star = Body::star(20000.0, 50.0);
  universe.add_body(star);

  add_planet(&mut universe, None);
  let mut star_count = 1;

  let (w, h) = canvas.output_size()?;
  println!("Canvas size: {}x{}", w, h);
  let mut renderer = Renderer::new(canvas, 3.0, w, h);

  let mut event_pump = sdl_context.event_pump()?;

  let mut last_frame = Instant::now();
  let mut paused = false;
  let mut simulation_speed = SIMULATION_SPEED;

  'running: loop {
    let frame_start = Instant::now();

    for event in event_pump.poll_iter() {
      match event {
        Event::Quit { .. }
        | Event::KeyDown {
            keycode: Some(Keycode::Escape),
            ..
          } => break 'running,
        Event::KeyDown {
          keycode: Some(Keycode::Space),
          ..
        } => {
          paused = !paused;
        }
        Event::KeyDown { 
          keycode: Some(Keycode::N),
          ..
        } => {
          add_planet(&mut universe, None);
          println!("Added planet, total bodies: {}", universe.bodies.len());
        }
        Event::KeyDown {
          keycode: Some(Keycode::O),
          repeat: false,
          ..
        } => {
          add_planet(&mut universe, Some(star_count));
          println!("Added orbiting planet, total bodies: {}", universe.bodies.len());
        }
        Event::KeyDown { 
          keycode: Some(Keycode::B),
          ..
        } => {
          create_binary_system(&mut universe);
          star_count = 2;
          println!("Created binary system");
        }
        Event::KeyDown { 
          keycode: Some(Keycode::Plus) | Some(Keycode::Equals),
          ..
        } => {
          renderer.zoom_in();
        }
        Event::KeyDown { 
          keycode: Some(Keycode::Minus),
          ..
        } => {
          renderer.zoom_out();
        }
        Event::KeyDown { 
          keycode: Some(Keycode::T),
          ..
        } => {
          renderer.toggle_trails();
          println!("Toggled trails: {}", renderer.show_trails);
        }
        Event::KeyDown { 
          keycode: Some(Keycode::C),
          ..
        } => {
          for body in &mut universe.bodies {
            body.clear_trail();
          }
          println!("Cleared trails");
        }
        Event::KeyDown { 
          keycode: Some(Keycode::LeftBracket),
          ..
        } => {
          simulation_speed *= 0.5;
          println!("Simulation speed: {:.2}x", simulation_speed);
        }
        Event::KeyDown { 
          keycode: Some(Keycode::RightBracket),
          ..
        } => {
          simulation_speed *= 2.0;
          println!("Simulation speed: {:.2}x", simulation_speed);
        }
        Event::KeyDown {
          keycode: Some(Keycode::Backslash),
          ..
        } => {
          simulation_speed = 1.0;
          println!("Simulation speed reset to real-time");
        }
        _ => {}
      }
    }

    if !paused {
      let dt = simulation_speed / TARGET_FPS as f64;
      let substeps = 1000;
      let sub_dt = dt / substeps as f64;
      for _ in 0..substeps-1 {
        universe.step(sub_dt, false);
      }
      universe.step(sub_dt, true);
      // universe.step(dt);	
    }
    if universe.bodies.len() > 1 {
      let dist = universe.bodies[1].position.distance_to(&Vec2::zero());
      // println!("Planet distance: {:.2}", dist);
    }

    renderer.render(&universe);

    let frame_time = frame_start.elapsed();
    if frame_time < FRAME_TIME {
      std::thread::sleep(FRAME_TIME - frame_time);
    }

    last_frame = Instant::now();
  }

  Ok(())
}


fn create_binary_system(universe: &mut Universe) {
  universe.bodies.clear();

  let separation = 100.0;
  let star_mass = 20000.0;

  let r = separation / 2.0;

  let orbital_speed = (universe.gravitational_constant * star_mass / (r*4.0)).sqrt();

    println!("Binary system:");
    println!("  Separation: {}", separation);
    println!("  Each star distance from center: {}", r);
    println!("  Orbital speed: {}", orbital_speed);
    println!("  G: {}", universe.gravitational_constant);

  let star1 = Body::new(
    Vec2 { x: -r, y: 0.0 },
    Vec2 { x: 0.0, y: orbital_speed },
    star_mass,
    20.0,
    Color { r: 255, g: 200, b: 100 },
  );

  let star2 = Body::new(
    Vec2 { x: r, y: 0.0 },
    Vec2 { x: 0.0, y: -orbital_speed },
    star_mass,
    20.0,
    Color { r: 100, g: 200, b: 255 },
  );

  universe.add_body(star1);
  universe.add_body(star2);
}

fn add_planet(universe: &mut Universe, orbit_star_count: Option<usize>) {
  let mut rng = rand::thread_rng();

  // random orbital distance between 500 and 2500
  let distance = rng.gen_range(500.0..2500.0);

  // random angle
  let angle = rng.gen_range(0.0..std::f64::consts::TAU);

  // random mass (earth to jupiter)
  let mass = rng.gen_range(1.0..10.0);

  let (center, center_velocity, star_mass, orbital_velocity) =
    if let Some(count) = orbit_star_count {
      let stars = &universe.bodies[..count];
      let star_mass: f64 = stars.iter().map(|star| star.mass).sum();
      let center = stars.iter().fold(Vec2::zero(), |sum, star| sum + star.position * star.mass)
        / star_mass;
      let center_velocity = stars.iter()
        .fold(Vec2::zero(), |sum, star| sum + star.velocity * star.mass) / star_mass;
      let speed = (universe.gravitational_constant * (star_mass + mass) / distance).sqrt();
      (center, center_velocity, star_mass, speed)
    } else {
      let star_mass = universe.bodies[0].mass;
      let speed = (universe.gravitational_constant * star_mass / distance).sqrt() / 2.0;
      (Vec2::zero(), Vec2::zero(), star_mass, speed)
    };

  let radial = Vec2::new(angle.cos(), angle.sin());
  let tangent = Vec2::new(-radial.y, radial.x);
  let position = center + radial * distance;
  let velocity = center_velocity + tangent * orbital_velocity;

  // radius proportional to mass^(1/3)
  let radius = rng.gen_range(5.0..15.0);
  // let position = Vec2 {
  //   x: rng.gen_range(-300.0..300.0),
  //   y: rng.gen_range(-300.0..300.0),
  // };
  // let velocity = Vec2 {
  //   x: rng.gen_range(-1e3..1e3),
  //   y: rng.gen_range(-1e3..1e3),
  // };
  let color = Color {
    r: rng.gen_range(100..256) as u8,
    g: rng.gen_range(100..256) as u8,
    b: rng.gen_range(100..256) as u8,
  };

	println!("Planet details:");
	println!("  Distance from orbit center: {}", distance);
	println!("  Position: {:?}", position);
	println!("  Orbital speed: {}", orbital_velocity);
	println!("  Velocity: {:?}", velocity);
	println!("  Mass: {}", mass);
	println!("  Star mass: {}", star_mass);
	println!("  G constant: {}", universe.gravitational_constant);

  let planet = Body::new(position, velocity, mass, radius, color);
  universe.add_body(planet);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new_planet_keeps_its_distance_around_a_moving_star() {
    let mut universe = Universe::new(1.0);
    let mut star = Body::star(20000.0, 50.0);
    star.position = Vec2::new(30.0, -20.0);
    star.velocity = Vec2::new(2.0, -3.0);
    universe.add_body(star);

    add_planet(&mut universe, Some(1));
    let star = &universe.bodies[0];
    let planet = &universe.bodies[1];
    let distance = planet.position.distance_to(&star.position);
    let period = std::f64::consts::TAU * distance
      / (planet.velocity - star.velocity).magnitude();
    let steps = 10_000;

    for _ in 0..steps {
      universe.step(period / f64::from(steps), false);
      let current_distance = universe.bodies[1].position.distance_to(&universe.bodies[0].position);
      assert!((current_distance / distance - 1.0).abs() < 0.001);
    }
  }
}
