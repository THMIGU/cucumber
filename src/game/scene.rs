use std::time::Duration;

use glam::Vec2;
use hecs::World;
use winit_input_map::InputMap;

use crate::{
	core::input::Action,
	error::AppResult,
	game::{
		components::{
			ChildOf,
			enemy::{Enemy, Follow},
			gun::{Gun, TargetAngle},
			physics::{Collider, Speed, Transform},
			player::{Player, PlayerMovement},
			texture::Texture,
			velocity::Velocity,
		},
		systems::{
			input::input_system, movement::movement_system, physics::physics_system,
			render::render_system,
		},
	},
	graphics::{backend::wgpu_backend::WgpuBackend, camera::Camera},
};

pub struct Scene {
	pub world: World,
	pub camera: Camera,
	pub accumulator: Duration,
}

impl Scene {
	pub fn new(wgpu: &mut WgpuBackend) -> AppResult<Self> {
		let red_texture = wgpu.create_texture(Some("red"), "red.png")?;
		let shotgun_texture = wgpu.create_texture(Some("shotgun"), "shotgun.png")?;
		let goober_texture = wgpu.create_texture(Some("goober"), "goober.png")?;

		let mut world = World::new();

		let player = world.spawn((
			Player,
			Texture(red_texture),
			Transform {
				position: Vec2::ZERO,
				origin: (0.5625, 1.0).into(),
				scale: (8.0, 12.0).into(),
				rotation: 0.0,
			},
			Collider {
				size: (8.0, 12.0).into(),
				origin: (0.5625, 1.0).into(),
			},
			Velocity(Vec2::ZERO),
			PlayerMovement(Vec2::ZERO),
			Speed(1000.0),
		));

		world.spawn((
			Gun,
			Texture(shotgun_texture),
			Transform {
				position: Vec2::ZERO,
				origin: (1.3, 0.4).into(),
				scale: (17.0, 5.0).into(),
				rotation: 0.0,
			},
			TargetAngle(0.0),
			ChildOf(player),
		));

		for _ in 0..5 {
			world.spawn((
				Enemy,
				Texture(goober_texture),
				Transform {
					position: (rand::random_range(-90.0..90.0), rand::random_range(-90.0..90.0))
						.into(),
					origin: (0.5, 1.0).into(),
					scale: (7.5, 7.5).into(),
					rotation: 0.0,
				},
				Collider {
					size: (7.5, 7.5).into(),
					origin: (0.5, 1.0).into(),
				},
				Velocity(Vec2::ZERO),
				Follow(player),
				Speed(500.0),
			));
		}

		let camera = Camera::new(Some("camera"));

		Ok(Self {
			world,
			camera,
			accumulator: Duration::ZERO,
		})
	}

	pub fn render(&self, wgpu: &mut WgpuBackend) -> AppResult {
		render_system(wgpu, &self.camera, &self.world)
	}

	pub fn input(&mut self, input: &InputMap<Action>) {
		input_system(&mut self.world, input);
	}

	pub fn update(&mut self, dt: Duration) {
		self.accumulator += dt;

		movement_system(&mut self.world, dt);
		physics_system(&mut self.world, dt);
	}
}
