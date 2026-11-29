use hecs::World;
use winit_input_map::InputMap;

use crate::{
	core::{input::Action, transform::Transform},
	game::components::player::PlayerMovement,
};

pub fn player_input(world: &mut World, input: &InputMap<Action>) {
	for (movement, transform) in world.query_mut::<(&mut PlayerMovement, &mut Transform)>() {
		let h_axis = input.axis(Action::Right, Action::Left);
		let v_axis = input.axis(Action::Down, Action::Up);

		movement.0.x = h_axis;
		movement.0.y = v_axis;

		let dead_zone = 0.2;
		if h_axis.abs() > dead_zone {
			transform.scale.x = transform.scale.x.abs() * -h_axis.signum();
		}
	}
}
