use glam::Vec2;

pub use crate::core::transform::Transform;

#[derive(Clone, Copy)]
pub struct Speed(pub f32);

#[derive(Clone, Copy)]
pub struct Collider {
	pub size: Vec2,
	pub origin: Vec2,
}
