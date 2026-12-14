use avian3d::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

#[derive(Component)]
pub struct CameraSettings {
    sensitivity: f32,
    max_angle: f32,
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerVisual {
    yaw: f32,
}

pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands
        .spawn((
            Player,
            RigidBody::Dynamic,
            Collider::cuboid(1.0, 2.0, 1.0),
            LockedAxes::ROTATION_LOCKED,
            Transform::default(),
        ))
        .with_child((
            PlayerVisual { yaw: 0.0 },
            Mesh3d(meshes.add(Capsule3d::default())),
            MeshMaterial3d(materials.add(Color::srgb(1.0, 1.0, 1.0))),
            Transform::default(),
        ))
        .with_child((
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: 90.0_f32.to_radians(),
                ..default()
            }),
            Transform::from_xyz(0.0, 0.75, 0.0),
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
    mut camera_query: Query<
        (&mut Transform, &mut CameraSettings),
        (With<Camera3d>, Without<PlayerVisual>),
    >,
    mut visual_query: Query<
        (&mut Transform, &mut PlayerVisual),
        (Without<Camera3d>, Without<Player>),
    >,
) {
    let delta = mouse_motion.delta;

    if delta == Vec2::ZERO {
        return;
    }

    let Ok((mut camera, camera_settings)) = camera_query.single_mut() else {
        return;
    };
    let Ok((mut visual_transform, mut visual)) = visual_query.single_mut() else {
        return;
    };

    let (_, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);

    visual.yaw -= delta.x * camera_settings.sensitivity;

    let pitch = (pitch - delta.y * camera_settings.sensitivity)
        .clamp(-camera_settings.max_angle, camera_settings.max_angle);

    visual_transform.rotation = Quat::from_rotation_y(visual.yaw);
    camera.rotation = Quat::from_euler(EulerRot::YXZ, visual.yaw, pitch, 0.0);
}

pub fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    visual_query: Query<&PlayerVisual>,
    player: Single<&mut LinearVelocity, With<Player>>,
) {
    let Ok(visual) = visual_query.single() else {
        return;
    };
    let mut velocity = player.into_inner();
    let mut local = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        local.z -= 1.0; // forward is -Z in Bevy
    }
    if keyboard.pressed(KeyCode::KeyS) {
        local.z += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        local.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        local.x += 1.0;
    }

    let direction = (Quat::from_rotation_y(visual.yaw) * local).normalize_or_zero();
    let speed = 5.0;

    velocity.x = direction.x * speed;
    velocity.z = direction.z * speed;
}
