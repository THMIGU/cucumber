use std::f32::consts::PI;

use glam::Vec2;
use hecs::World;
use winit_input_map::InputMap;

use crate::{core::input::Action, game::components::gun::TargetAngle};

pub fn gun_input(world: &mut World, input: &InputMap<Action>) {
	for target in world.query_mut::<&mut TargetAngle>() {
		let h_axis = input.axis(Action::RStickRight, Action::RStickLeft);
		let v_axis = input.axis(Action::RStickDown, Action::RStickUp);

		let vec: Vec2 = (h_axis, v_axis).into();
		if vec.length() > 0.4 {
			target.0 = v_axis.atan2(h_axis) + PI;
		}
	}
}
