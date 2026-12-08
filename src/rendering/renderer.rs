use rand::{rngs::StdRng, Rng, SeedableRng};
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::pixels::Color as SdlColor;
use sdl2::rect::Point;
use crate::physics::{Universe, Vec2, Body};

pub struct Renderer {
    canvas: Canvas<Window>,
    pub scale: f64,
    pub camera_offset: Vec2,
    width: u32,
    height: u32,
    starfield: [(SdlColor, Vec<Point>); 3],
    pub show_trails: bool,
}

impl Renderer {
  pub fn new(canvas: Canvas<Window>, scale: f64, width: u32, height: u32) -> Self {
      let mut rng = StdRng::seed_from_u64(42);
      let starfield = [
          (SdlColor::RGB(58, 64, 76), 100, 1),
          (SdlColor::RGB(100, 110, 128), 45, 1),
          (SdlColor::RGB(132, 144, 166), 12, 2),
      ].map(|(color, count, size)| {
          let mut points = Vec::new();
          for _ in 0..count {
              let x = rng.gen_range(0..width) as i32;
              let y = rng.gen_range(0..height) as i32;
              for dy in 0..size {
                  for dx in 0..size {
                      points.push(Point::new(x + dx, y + dy));
                  }
              }
          }
          (color, points)
      });

      Self {
          canvas,
          scale,
          camera_offset: Vec2::zero(),
          width,
          height,
          starfield,
          show_trails: false,
      }
  }

  fn world_to_screen(&self, world_pos: Vec2) -> Point {
    // apply camera offset
    let relative = world_pos - self.camera_offset;

    // convert to screen space (center of screen is origin)
    let screen_x = (self.width as f64 / 2.0) + (relative.x / self.scale);
    let screen_y = (self.height as f64 / 2.0) - (relative.y / self.scale);

    Point::new(screen_x as i32, screen_y as i32)
  }

  fn world_to_screen_distance(&self, world_distance: f64) -> i32 {
    (world_distance / self.scale).max(1.0) as i32
  }

  pub fn clear(&mut self) {
    self.canvas.set_draw_color(SdlColor::RGB(0, 0, 0));
    self.canvas.clear();
  }

  pub fn render(&mut self, universe: &Universe) {
    self.clear();

    for (color, points) in &self.starfield {
      self.canvas.set_draw_color(*color);
      if let Err(e) = self.canvas.draw_points(points.as_slice()) {
        eprintln!("Error drawing starfield: {}", e);
      }
    }

    // draw trails first so they appear behind bodies
    if self.show_trails {
      for body in &universe.bodies {
        self.draw_trail(&body);
      }
    }

    for body in &universe.bodies {
      self.draw_body(body);
    }

    self.canvas.present();
  }

  fn draw_trail(&mut self, body: &Body) {
    if body.trail.len() < 2 {
      return;
    }
    
    let trail_length = body.trail.len();

    for i in 0..trail_length-1 {
      let fade = i as f64 / trail_length as f64;
      let dimmed_color = body.color.dimmed(fade * 0.6 + 0.1);

      self.canvas.set_draw_color(SdlColor::RGB(dimmed_color.r, dimmed_color.g, dimmed_color.b));

      let p1 = self.world_to_screen(body.trail[i]);
      let p2 = self.world_to_screen(body.trail[i+1]);

      // println!("Drawing trail segment {}-{} from {:?} to {:?} color: {:?}", i, i+1, p1, p2, dimmed_color);

      if let Err(e) = self.canvas.draw_line(p1, p2) {
        eprintln!("Error drawing trail line: {}", e);
      }
    }
  }

  fn draw_body(&mut self, body: &crate::physics::Body) {
    let screen_pos = self.world_to_screen(body.position);
    let screen_radius = self.world_to_screen_distance(body.radius) as i32;

    self.canvas.set_draw_color(SdlColor::RGB(body.color.r, body.color.g, body.color.b));
    self.draw_filled_circle(screen_pos.x, screen_pos.y, screen_radius);
  }

  fn draw_filled_circle(&mut self, center_x: i32, center_y: i32, radius: i32) {
    // for each horizonal line in the circle, draw it.
    for y in -radius..=radius {
      let x_extent = ((radius * radius - y * y) as f64).sqrt() as i32;
      for x in -x_extent..=x_extent {
        let _ = self.canvas.draw_point(Point::new(center_x + x, center_y + y));
      }
    }
  }

  pub fn zoom_in(&mut self) {
    self.scale *= 1.1;
  }

  pub fn zoom_out(&mut self) {
    self.scale *= 0.9;
  }

  pub fn pan(&mut self, delta: Vec2) {
    self.camera_offset += delta;
  }

  pub fn toggle_trails(&mut self) {
    self.show_trails = !self.show_trails;
  }

}
