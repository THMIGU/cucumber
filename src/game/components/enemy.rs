use hecs::Entity;

#[derive(Clone, Copy)]
pub struct Enemy;

#[derive(Clone, Copy)]
pub struct Follow(pub Entity);
