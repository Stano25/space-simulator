use bevy_ecs::prelude::*;
use glam::Vec3;

// Values for tracking camera
pub const DEFAULT_TRACK_YAW: f32 = -0.6579059;
pub const DEFAULT_TRACK_PITCH: f32 = -0.98202246;
pub const DEFAULT_TRACK_DIRECTION: Vec3 = Vec3::new(
    0.4394277333858533,
    -0.8316222270343265,
    -0.33956993187536316,
);
const DEFAULT_ZOOMOUT: f32 = 30.0;

#[derive(Resource)]
pub struct TrackingState {
    pub active: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub direction: Vec3,
    pub zoomout: f32,
    pub target_index: usize,
}

impl Default for TrackingState {
    fn default() -> Self {
        TrackingState {
            active: false,
            yaw: DEFAULT_TRACK_YAW,
            pitch: DEFAULT_TRACK_PITCH,
            direction: DEFAULT_TRACK_DIRECTION,
            zoomout: DEFAULT_ZOOMOUT,
            target_index: 0,
        }
    }
}

impl TrackingState {
    pub fn reset_zoom(&mut self) {
        self.zoomout = DEFAULT_ZOOMOUT;
    }
    pub fn recalculate_dir(&mut self) {
        let pcos = self.pitch.cos();
        self.direction = Vec3 {
            x: pcos * self.yaw.cos(),
            y: self.pitch.sin(),
            z: pcos * self.yaw.sin(),
        }
    }
}
