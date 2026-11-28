use crate::camera::components::{TrackingState, TRACK_YAW, TRACK_PITCH, TRACK_DIRECTION};

use engine::{render::{camera::Camera, instance::Transform}};

use bevy_ecs::prelude::*;

pub fn tracking_camera_system(
    tracking_state: Res<TrackingState>,
    mut camera_query: Query<&mut Camera>,
    objects: Query<&Transform>,
) {
    // Update camera transform
    if tracking_state.state {
        let Some(mut camera) = camera_query.iter_mut().next() else {
            return;
        };

        camera.yaw = TRACK_YAW;
        camera.pitch = TRACK_PITCH;
        let Some(target) = objects.iter().next() else {
            return;
        };
        camera.position = target.position - TRACK_DIRECTION * target.scale.as_dvec3() * 50.0;
    }
}
