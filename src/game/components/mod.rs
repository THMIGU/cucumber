pub mod enemy;
pub mod gun;
pub mod physics;
pub mod player;
pub mod texture;
pub mod velocity;

use hecs::Entity;

#[derive(Clone, Copy)]
pub struct ChildOf(pub Entity);
