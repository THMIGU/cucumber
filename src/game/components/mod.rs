pub mod enemy;
pub mod gun;
pub mod player;
pub mod texture;
pub mod velocity;

use hecs::Entity;

pub struct ChildOf(pub Entity);

pub struct Speed(pub f32);
