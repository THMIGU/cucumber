use std::{f32::consts::TAU, time::Duration};

use glam::Vec2;
use hecs::World;

use crate::{
	core::transform::Transform,
	game::components::{child::ChildOf, gun::TargetAngle},
};

pub fn lerp_angle(from: f32, to: f32, t: f32) -> f32 {
	let diff = (to - from).rem_euclid(TAU);
	let shortest_distance = (2.0 * diff).rem_euclid(TAU) - diff;
	from + shortest_distance * t
}

pub fn gun_movement(world: &mut World, dt: Duration) {
	let delta = dt.as_secs_f32();

	for (target, transform) in world.query_mut::<(&TargetAngle, &mut Transform)>() {
		let lerp_speed = 15.0;
		transform.rotation = lerp_angle(transform.rotation, target.0, delta * lerp_speed);

		if transform.rotation.cos() < 0.0 {
			transform.scale.y = -transform.scale.y.abs();
		} else {
			transform.scale.y = transform.scale.y.abs();
		}
	}

	for (parent, transform) in world
		.query::<(&ChildOf, &mut Transform)>()
		.iter()
	{
		if let Ok(parent_transform) = world.get::<&Transform>(parent.0) {
			let offset = Vec2::new(0.5, -6.0);
			let lerp_speed = 50.0;
			transform.position = transform
				.position
				.lerp(parent_transform.position + offset, delta * lerp_speed);
		}
	}
}
