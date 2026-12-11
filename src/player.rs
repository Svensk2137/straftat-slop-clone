use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

#[derive(Component)]
pub struct CameraSettings {
    sensitivity: f32,
    max_angle: f32,
}

pub fn spawn(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 90.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(0.0, 1.0, 0.0),
        CameraSettings {
            sensitivity: 0.003,
            max_angle: 89.0_f32.to_radians(),
        },
    ));
}

pub fn lock_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

pub fn update_camera(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut camera_query: Query<(&mut Transform, &mut CameraSettings), With<Camera3d>>,
) {
    let delta = mouse_motion.delta;

    if delta == Vec2::ZERO {
        return;
    }

    let Ok((mut camera, camera_settings)) = camera_query.single_mut() else {
        return;
    };

    let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);

    let yaw = yaw - delta.x * camera_settings.sensitivity;

    let pitch = (pitch - delta.y * camera_settings.sensitivity)
        .clamp(-camera_settings.max_angle, camera_settings.max_angle);

    camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
}
