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
        tracking_state.active = !tracking_state.active;
    }

    if tracking_state.active {
        // Tab -> cycle to the next tracked target
        if input.is_key_just_pressed(KeyCode::Tab) {
            tracking_state.target_index = tracking_state.target_index.wrapping_add(1);
            tracking_state.reset_zoom();
        }

        // Mouse wheel -> tracking zoom (scroll up zooms in)
        let scroll_delta = input.get_scroll_delta().y as f64;
        if scroll_delta != 0.0 {
            tracking_state.zoomout = (tracking_state.zoomout - scroll_delta * 2.0).clamp(1.0, 500.0);
        }
    }
}
