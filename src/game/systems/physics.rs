use std::time::Duration;

use glam::Vec2;
use hecs::World;

use crate::game::components::{
	physics::{Collider, Transform},
	velocity::Velocity,
};

#[rustfmt::skip]
fn intersects(a: Vec2, ac: &Collider, b: Vec2, bc: &Collider) -> bool {
	let a_min = a - ac.origin * ac.size;
	let a_max = a_min + ac.size;

	let b_min = b - bc.origin * bc.size;
	let b_max = b_min + bc.size;

	a_min.x < b_max.x &&
	a_max.x > b_min.x &&
	a_min.y < b_max.y &&
	a_max.y > b_min.y
}

fn get_overlap(a: Vec2, ac: &Collider, b: Vec2, bc: &Collider) -> Option<Vec2> {
	let a_min = a - ac.origin * ac.size;
	let a_max = a_min + ac.size;

	let b_min = b - bc.origin * bc.size;
	let b_max = b_min + bc.size;

	let overlap = Vec2::new(
		a_max.x.min(b_max.x) - a_min.x.max(b_min.x),
		a_max.y.min(b_max.y) - a_min.y.max(b_min.y),
	);

	if overlap.x <= 0.0 || overlap.y <= 0.0 {
		return None;
	}

	Some(overlap)
}

fn center(pos: Vec2, collider: &Collider) -> Vec2 {
	pos + (Vec2::splat(0.5) - collider.origin) * collider.size
}

fn resolve_collision(
	position: &mut Vec2,
	velocity: &mut Velocity,
	collider: &Collider,
	other_position: Vec2,
	other_collider: &Collider,
	overlap: Vec2,
) {
	let delta = center(*position, collider) - center(other_position, other_collider);

	if overlap.x < overlap.y {
		position.x += overlap.x * delta.x.signum();

		if velocity.0.x * delta.x < 0.0 {
			velocity.0.x = 0.0;
		}
	} else {
		position.y += overlap.y * delta.y.signum();

		if velocity.0.y * delta.y < 0.0 {
			velocity.0.y = 0.0;
		}
	}
}

pub fn physics_system(world: &mut World, dt: Duration) {
	for (transform, velocity) in world.query_mut::<(&mut Transform, &Velocity)>() {
		transform.position += velocity.0 * dt.as_secs_f32();
	}

	let mut colliders: Vec<(&mut Transform, &mut Velocity, &Collider)> = vec![];
	for collision_data in world.query_mut::<(&mut Transform, &mut Velocity, &Collider)>() {
		colliders.push(collision_data);
	}

	for i in 0..colliders.len() {
		for j in (i + 1)..colliders.len() {
			let a = &colliders[i];
			let b = &colliders[j];

			if intersects(a.0.position, a.2, b.0.position, b.2) {
				let Some(overlap) = get_overlap(a.0.position, a.2, b.0.position, b.2) else {
					continue;
				};

				let a_pos = a.0.position;
				let a_collider = a.2;

				let b = &mut colliders[j];

				resolve_collision(&mut b.0.position, b.1, b.2, a_pos, a_collider, overlap);
			}
		}
	}
}
