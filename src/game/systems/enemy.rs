use std::time::Duration;

use hecs::World;

use crate::{
	core::transform::Transform,
	game::components::{Speed, enemy::Follow, velocity::Velocity},
};

pub fn enemy_movement(world: &mut World, dt: Duration) {
	let delta = dt.as_secs_f32();
	let damping = 10.0;
	let decay = (-damping * delta).exp();

	for (follow, transform, velocity, speed) in world
		.query::<(&Follow, &Transform, &mut Velocity, &Speed)>()
		.iter()
	{
		if let Ok(follow_transform) = world.get::<&Transform>(follow.0) {
			let dir = (follow_transform.position - transform.position).normalize_or_zero();

			let acceleration = dir * speed.0;
			velocity.0 = velocity.0 * decay + acceleration * ((1.0 - decay) / damping);
		}
	}
}
