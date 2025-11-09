use super::{Body, Vec2};

pub struct Universe {
    pub bodies: Vec<Body>,
    pub gravitational_constant: f64,
}

impl Universe {
  pub fn new(gravitational_constant: f64) -> Self {
    Self {
      bodies: Vec::new(),
      gravitational_constant,
    }
  }

  // pub fn new_default() -> Self {
  //   Self::new(1.0)
  // }

  pub fn add_body(&mut self, body: Body) {
    self.bodies.push(body);
  }

  pub fn gravitational_force(&self, body1: &Body, body2: &Body) -> Vec2 {
    let direction = body2.position - body1.position;
    let distance_sq = direction.magnitude_squared();
    let softening = 0.01;
    let distance_sq_softened = distance_sq + softening * softening;
    if distance_sq < 1e-10 {
      return Vec2::zero();
    }

    let force_magnitude = self.gravitational_constant * body1.mass * body2.mass / distance_sq_softened;

    let distance = distance_sq_softened.sqrt();
    direction * (force_magnitude / distance)
  }

  pub fn step(&mut self, step: f64) {
    let dt = step;

    for body in self.bodies.iter_mut() {
      body.reset_acceleration();
    }

    let body_count = self.bodies.len();

    for i in 0..body_count {
      for j in (i + 1)..body_count {
        let (body_i, body_j) = {
          let body_i = &self.bodies[i];
          let body_j = &self.bodies[j];
          (body_i.clone(), body_j.clone())
        };
        let force = self.gravitational_force(&body_i, &body_j);
        // println!("Force between body {} and {}: {:?}", i, j, force);
        // println!("  Body {} acceleration before: {:?}", i, self.bodies[i].acceleration);
        self.bodies[i].apply_force(force);
        self.bodies[j].apply_force(-force);
        // println!("  Body {} acceleration after: {:?}", i, self.bodies[i].acceleration);
      }
    }

    for body in self.bodies.iter_mut() {
      body.update(dt);
    }
  }

  #[allow(dead_code)]
  pub fn kinetic_energy(&self) -> f64 {
    self.bodies.iter()
      .map(|b| 0.5 * b.mass * b.velocity.magnitude_squared())
      .sum()
  }

  #[allow(dead_code)]
  pub fn potential_energy(&self) -> f64 {
    let mut total = 0.0;
    let body_count = self.bodies.len();

    for i in 0..body_count {
      for j in (i + 1)..body_count {
        let body_i = &self.bodies[i];
        let body_j = &self.bodies[j];
        let distance = body_i.position.distance_to(&body_j.position);
        if distance > 1e-10 {
          total -= self.gravitational_constant * body_i.mass * body_j.mass / distance;
        }
      }
    }
    total
  }

  #[allow(dead_code)]
  pub fn total_energy(&self) -> f64 {
    self.kinetic_energy() + self.potential_energy()
  }

}
