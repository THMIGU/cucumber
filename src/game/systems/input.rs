use hecs::World;
use winit_input_map::InputMap;

use crate::{
	core::input::Action,
	game::systems::{gun::input::gun_input, player::input::player_input},
};

pub fn input_system(world: &mut World, input: &InputMap<Action>) {
	player_input(world, input);
	gun_input(world, input);
}
