use std::time::Duration;

use hecs::World;
use winit_input_map::InputMap;

use crate::{
	core::input::Action,
	game::components::{
		physics::{Speed, Transform},
		player::PlayerMovement,
		velocity::Velocity,
	},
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

pub fn player_movement(world: &mut World, dt: Duration) {
	let delta = dt.as_secs_f32();
	let damping = 10.0;
	let decay = (-damping * delta).exp();

	for (velocity, movement, speed) in world.query_mut::<(&mut Velocity, &PlayerMovement, &Speed)>()
	{
		let input = movement
			.0
			.clamp_length_max(1.0);
		let acceleration = input * speed.0;

		velocity.0 = velocity.0 * decay + acceleration * ((1.0 - decay) / damping);
	}
}
