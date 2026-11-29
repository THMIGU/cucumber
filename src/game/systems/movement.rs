use std::time::Duration;

use hecs::World;

use crate::game::systems::{enemy::enemy_movement, gun::gun_movement, player::player_movement};

pub fn movement_system(world: &mut World, dt: Duration) {
	player_movement(world, dt);
	gun_movement(world, dt);
	enemy_movement(world, dt);
}
