use super::vec2::Vec2;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }
    pub fn yellow() -> Self {
        Color { r: 255, g: 255, b: 0 }
    }
    pub fn blue() -> Self {
        Color { r: 0, g: 0, b: 255 }
    }
    pub fn red() -> Self {
        Color { r: 255, g: 0, b: 0 }
    }
    pub fn green() -> Self {
        Color { r: 0, g: 255, b: 0 }
    }
    pub fn white() -> Self {
        Color { r: 255, g: 255, b: 255 }
    }

    /// Return a dimmed version of this color (for trails)
    pub fn dimmed(&self, factor: f64) -> Self {
        Self {
            r: (self.r as f64 * factor) as u8,
            g: (self.g as f64 * factor) as u8,
            b: (self.b as f64 * factor) as u8,
        }
    }

}

#[derive(Debug, Clone)]
pub struct Body {
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub mass: f64,
    pub radius: f64,
    pub color: Color,
    pub trail: VecDeque<Vec2>,
    pub trail_length: usize,
}

impl Body {
  pub fn new(position: Vec2, velocity: Vec2, mass: f64, radius: f64, color: Color) -> Self {
      Body {
          position,
          velocity,
          acceleration: Vec2::new(0.0, 0.0),
          mass,
          radius,
          color,
          trail: VecDeque::new(),
          trail_length: 500,
      }
  }

  pub fn star(mass: f64, radius: f64) -> Self {
    Self::new(
      Vec2::zero(),
      Vec2::zero(),
      mass,
      radius,
      Color::yellow(),
    )
  }

  pub fn apply_force(&mut self, force: Vec2) {
      self.acceleration += force / self.mass;
  }

  pub fn reset_acceleration(&mut self) {
      self.acceleration = Vec2::zero();
  }

  pub fn update(&mut self, dt: f64, record_trail: bool) {
      self.velocity = self.velocity + self.acceleration * dt;
      self.position = self.position + self.velocity * dt;

      // add current position to trail
      if record_trail {
          self.record_trail_point();
      }
  }

  fn record_trail_point(&mut self) {
      self.trail.push_back(self.position);
      // keep trail at max length
      if self.trail.len() > self.trail_length {
          self.trail.pop_front();
      }
  }

  pub fn clear_trail(&mut self) {
      self.trail.clear();
  }

}

