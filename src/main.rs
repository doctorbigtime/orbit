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
      .window("Physics Simulation", 1200, 1024)
      .resizable()
      .build()
      .map_err(|e| e.to_string())?;

  let canvas = window.into_canvas().build().map_err(|e| e.to_string())?;

  let mut universe = Universe::new(1.0);

  let star = Body::star(2000000.0, 50.0);
  universe.add_body(star);

  add_random_planet(&mut universe);

  let (w, h) = canvas.output_size()?;
  println!("Canvas size: {}x{}", w, h);
  let mut renderer = Renderer::new(canvas, 3.0, w, h);

  let mut event_pump = sdl_context.event_pump()?;

  // let mut last_frame = Instant::now();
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
          add_random_planet(&mut universe);
          println!("Added planet, total bodies: {}", universe.bodies.len());
        }
        Event::KeyDown { 
          keycode: Some(Keycode::B),
          ..
        } => {
          create_binary_system(&mut universe);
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
        Event::KeyDown {
          keycode: Some(keycode),
          ..
        } => {
          let pan_speed = 10.0;
          match keycode {
            Keycode::Left => renderer.pan(Vec2::new(-pan_speed, 0.0)),
            Keycode::Right => renderer.pan(Vec2::new(pan_speed, 0.0)),
            Keycode::Up => renderer.pan(Vec2::new(0.0, -pan_speed)),
            Keycode::Down => renderer.pan(Vec2::new(0.0, pan_speed)),
            _ => {}
          }
        }
        _ => {}
      }
    }

    if !paused {
      let dt = simulation_speed / TARGET_FPS as f64;
      let substeps = (simulation_speed * 500.0).ceil() as usize;
      let sub_dt = dt / substeps as f64;
      for _ in 0..substeps-1 {
        universe.step(sub_dt);
      }
      for body in &mut universe.bodies {
        body.record_trail_point();
      }
      // universe.step(dt);	
    }
    if universe.bodies.len() > 1 {
      let _dist = universe.bodies[1].position.distance_to(&Vec2::zero());
      // println!("Planet distance: {:.2}", dist);
    }

    renderer.render(&universe);

    let frame_time = frame_start.elapsed();
    if frame_time < FRAME_TIME {
      std::thread::sleep(FRAME_TIME - frame_time);
    }

    // last_frame = Instant::now();
  }

  Ok(())
}


fn create_binary_system(universe: &mut Universe) {
  universe.bodies.clear();

  let separation = 100.0;
  let star_mass = 1000.0;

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

	println!("Star 1: pos = {:?}, vel = {:?}", star1.position, star1.velocity);
	println!("Star 2: pos = {:?}, vel = {:?}", star2.position, star2.velocity);

  universe.add_body(star1);
  universe.add_body(star2);
}

fn add_random_planet(universe: &mut Universe) {
  let mut rng = rand::thread_rng();

  // random orbital distance between 100 and 500
  let distance = rng.gen_range(500.0..2500.0);

  // random angle
  let angle = rng.gen_range(0.0..std::f64::consts::TAU);

  // position on circle
  let position = Vec2 {
    x: distance * angle.cos(),
    y: distance * angle.sin(),
  };

  // calculate orbital velocity
  // v = sqrt(G * M / r)
  let star_mass = universe.bodies[0].mass;
  let orbital_velocity = (universe.gravitational_constant * star_mass / distance).sqrt();
  let orbital_velocity = orbital_velocity / 2.0;

  // velocity perpendicular to position vector
  let velocity = Vec2 {
    x: -orbital_velocity * angle.sin(),
    y: orbital_velocity * angle.cos(),
  };
  
  // random mass (earth to jupiter)
  let mass = rng.gen_range(1.0..10.0);

  // radius proportional to mass^(1/3)
  let radius = rng.gen_range(5.0..15.0);
  let color = Color {
    r: rng.gen_range(100..256) as u8,
    g: rng.gen_range(100..256) as u8,
    b: rng.gen_range(100..256) as u8,
  };

	println!("Planet details:");
	println!("  Distance from star: {}", distance);
	println!("  Position: {:?}", position);
	println!("  Orbital speed: {}", orbital_velocity);
	println!("  Velocity: {:?}", velocity);
	println!("  Mass: {}", mass);
	println!("  Star mass: {}", star_mass);
	println!("  G constant: {}", universe.gravitational_constant);

  let planet = Body::new(position, velocity, mass, radius, color);
  universe.add_body(planet);
}
