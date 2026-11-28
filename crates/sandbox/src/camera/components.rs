use bevy_ecs::prelude::*;
use glam::DVec3;

// Values for tracking camera
pub const TRACK_YAW: f32 = -0.6579059;
pub const TRACK_PITCH: f32 = -0.98202246;
pub const TRACK_DIRECTION: DVec3 = DVec3::new(
    0.4394277333858533,
    -0.8316222270343265,
    -0.33956993187536316,
);

#[derive(Resource)]
pub struct TrackingState {
    pub state: bool,
    pub zoom: f64,
}

impl Default for TrackingState {
    fn default() -> Self {
        TrackingState {
            state: false,
            zoom: 50.0,
        }
    }
}
