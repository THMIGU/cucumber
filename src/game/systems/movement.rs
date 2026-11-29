use std::time::Duration;

use hecs::World;

use crate::game::systems::{gun::movement::gun_movement, player::movement::player_movement};

pub fn movement_system(world: &mut World, dt: Duration) {
	player_movement(world, dt);
	gun_movement(world, dt);
}
