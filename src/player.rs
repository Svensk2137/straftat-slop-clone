use avian3d::math::RVec3;
use avian3d::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::input::PlayerInput;

const PLAYER_SPEED: f32 = 5.0;
const GROUND_ACCELERATION: f32 = 40.0;
const GROUND_FRICTION: f32 = 8.0;
const STOP_SPEED: f32 = 2.0;
const AIR_ACCELERATION: f32 = 12.0;
const AIR_WISH_SPEED_CAP: f32 = 1.5;
const JUMP_SPEED: f32 = 5.5;
const GROUND_UPWARD_SPEED_THRESHOLD: f32 = 5.0;
const GROUND_NORMAL_MIN_DOT: f32 = 0.7;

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

#[derive(Component, Default, PartialEq, Eq, Clone, Copy)]
pub enum PlayerMovementMode {
    Grounded,
    #[default]
    Airborne,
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
            Friction::ZERO.with_combine_rule(CoefficientCombine::Min),
            Restitution::ZERO.with_combine_rule(CoefficientCombine::Min),
            ShapeCaster::new(
                Collider::cuboid(0.99, 0.1, 0.99), //edge bug!
                RVec3::new(0.0, -0.9, 0.0),
                Quat::IDENTITY,
                Dir3::NEG_Y,
            )
            .with_max_distance(0.15)
            .with_max_hits(1),
            PlayerMovementMode::default(),
            Transform::from_xyz(0.0, 1.0, 0.0),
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
    time: Res<Time>,
    player_input: Res<PlayerInput>,
    visual_query: Query<&PlayerVisual>,
    player: Single<(&ShapeHits, &mut PlayerMovementMode, &mut LinearVelocity), With<Player>>,
) {
    let Ok(visual) = visual_query.single() else {
        return;
    };
    let (ground_hits, mut movement_mode, mut velocity) = player.into_inner();

    let ground_normal = ground_hits
        .iter()
        .map(|hit| hit.normal1.normalize_or_zero())
        .find(|normal| normal.dot(Vec3::Y) >= GROUND_NORMAL_MIN_DOT);

    let is_rising = velocity.y > GROUND_UPWARD_SPEED_THRESHOLD;

    *movement_mode = if ground_normal.is_some() && !is_rising {
        PlayerMovementMode::Grounded
    } else {
        PlayerMovementMode::Airborne
    };

    let local = Vec3::new(player_input.movement.x, 0.0, -player_input.movement.y);
    let wish_direction = (Quat::from_rotation_y(visual.yaw) * local).normalize_or_zero();
    let ground_wish_direction = ground_normal
        .map(|normal| (wish_direction - normal * wish_direction.dot(normal)).normalize_or_zero())
        .unwrap_or(wish_direction);
    let delta_secs = time.delta_secs();

    match *movement_mode {
        PlayerMovementMode::Grounded => {
            apply_ground_friction(&mut velocity, delta_secs);
            accelerate_on_ground(
                &mut velocity,
                ground_wish_direction,
                PLAYER_SPEED,
                GROUND_ACCELERATION,
                delta_secs,
            );

            if player_input.jump {
                velocity.y = JUMP_SPEED;
                *movement_mode = PlayerMovementMode::Airborne;
            }
        }
        PlayerMovementMode::Airborne => air_accelerate(
            &mut velocity,
            wish_direction,
            PLAYER_SPEED,
            AIR_WISH_SPEED_CAP,
            AIR_ACCELERATION,
            delta_secs,
        ),
    }
}

fn apply_ground_friction(velocity: &mut LinearVelocity, delta_secs: f32) {
    let horizontal_speed = Vec2::new(velocity.x, velocity.z).length();
    if horizontal_speed == 0.0 {
        return;
    }

    let control = horizontal_speed.max(STOP_SPEED);
    let new_speed = (horizontal_speed - control * GROUND_FRICTION * delta_secs).max(0.0);
    let scale = new_speed / horizontal_speed;
    velocity.x *= scale;
    velocity.z *= scale;
}

fn accelerate_on_ground(
    velocity: &mut LinearVelocity,
    wish_direction: Vec3,
    wish_speed: f32,
    acceleration: f32,
    delta_secs: f32,
) {
    if wish_speed == 0.0 {
        return;
    }

    let current_speed = velocity.x * wish_direction.x
        + velocity.y * wish_direction.y
        + velocity.z * wish_direction.z;
    let add_speed = wish_speed - current_speed;

    if add_speed <= 0.0 {
        return;
    }

    let acceleration_speed = (acceleration * delta_secs * wish_speed).min(add_speed);
    velocity.x += acceleration_speed * wish_direction.x;
    velocity.y += acceleration_speed * wish_direction.y;
    velocity.z += acceleration_speed * wish_direction.z;
}

fn accelerate(
    velocity: &mut LinearVelocity,
    wish_direction: Vec3,
    wish_speed: f32,
    acceleration: f32,
    delta_secs: f32,
) {
    if wish_speed == 0.0 {
        return;
    }

    let current_speed = velocity.x * wish_direction.x + velocity.z * wish_direction.z;
    let add_speed = wish_speed - current_speed;
    if add_speed <= 0.0 {
        return;
    }

    let acceleration_speed = (acceleration * delta_secs * wish_speed).min(add_speed);
    velocity.x += acceleration_speed * wish_direction.x;
    velocity.z += acceleration_speed * wish_direction.z;
}

fn air_accelerate(
    velocity: &mut LinearVelocity,
    wish_direction: Vec3,
    wish_speed: f32,
    wish_speed_cap: f32,
    acceleration: f32,
    delta_secs: f32,
) {
    if wish_speed == 0.0 {
        return;
    }

    let capped_wish_speed = wish_speed.min(wish_speed_cap);
    let current_speed = velocity.x * wish_direction.x + velocity.z * wish_direction.z;
    let add_speed = capped_wish_speed - current_speed;
    if add_speed <= 0.0 {
        return;
    }

    // Keep the uncapped wish speed here to reproduce the classic air-acceleration quirk.
    let acceleration_speed = (acceleration * delta_secs * wish_speed).min(add_speed);
    velocity.x += acceleration_speed * wish_direction.x;
    velocity.z += acceleration_speed * wish_direction.z;
}
