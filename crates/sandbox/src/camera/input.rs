use crate::camera::components::TrackingState;

use engine::input::input::InputState;

use bevy_ecs::prelude::*;
use winit::keyboard::KeyCode;

pub fn tracking_state_input_system(
    input: Res<InputState>,
    mut tracking_state: ResMut<TrackingState>,
) {
    // Toggle state
    if input.is_key_just_pressed(KeyCode::KeyT) {
        tracking_state.state = !tracking_state.state;
    }
}
