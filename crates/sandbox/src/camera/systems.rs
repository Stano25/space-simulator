use crate::camera::components::TrackingState;

use engine::render::{camera::Camera, instance::Transform};

use bevy_ecs::prelude::*;

pub fn tracking_camera_system(
    tracking_state: Res<TrackingState>,
    mut camera_query: Query<&mut Camera>,
    objects: Query<(Entity, &Transform)>,
) {
    // Update camera transform
    if tracking_state.active {
        let Some(mut camera) = camera_query.iter_mut().next() else {
            return;
        };

        camera.yaw = tracking_state.yaw;
        camera.pitch = tracking_state.pitch;

        // Sort by Entity id
        let mut targets: Vec<(Entity, &Transform)> = objects.iter().collect();
        if targets.is_empty() {
            return;
        }
        targets.sort_by_key(|(entity, _)| *entity);

        let (_, target) = targets[tracking_state.target_index % targets.len()];
        camera.position = target.position -
            tracking_state.direction.as_dvec3() * target.scale.as_dvec3() * tracking_state.zoomout as f64;
    }
}
