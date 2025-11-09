pub mod vec2;
pub mod body;
pub mod universe;

pub use vec2::Vec2;
pub use body::{Body, Color};
pub use universe::Universe;

#[cfg(test)]
mod tests;
