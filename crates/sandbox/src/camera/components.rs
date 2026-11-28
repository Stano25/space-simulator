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
const DEFAULT_ZOOMOUT: f64 = 30.0;

#[derive(Resource)]
pub struct TrackingState {
    pub active: bool,
    pub zoomout: f64,
    pub target_index: usize,
}

impl Default for TrackingState {
    fn default() -> Self {
        TrackingState {
            active: false,
            zoomout: DEFAULT_ZOOMOUT,
            target_index: 0,
        }
    }
}

impl TrackingState {
    pub fn reset_zoom(&mut self) {
        self.zoomout = DEFAULT_ZOOMOUT;
    }
}
