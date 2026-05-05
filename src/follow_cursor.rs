use bevy::{prelude::*, window::PrimaryWindow};

use crate::PrimaryCamera;

pub struct FollowCursorPlugin;

impl Plugin for FollowCursorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, follow_cursor_system);
    }
}

#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct FollowCursor;

fn follow_cursor_system(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<PrimaryCamera>>,
    query: Query<&mut Transform, With<FollowCursor>>,
) {
    let (camera, camera_transform) = (camera.0, camera.1);

    if let Some(cursor_position) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world(camera_transform, cursor).ok())
        .map(|ray| ray.origin.truncate())
    {
        for mut transform in query {
            transform.translation = Vec3::new(
                cursor_position.x,
                cursor_position.y,
                transform.translation.z,
            );
        }
    }
}
