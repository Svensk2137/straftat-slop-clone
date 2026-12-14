mod hud;
mod input;
mod player;

use avian3d::prelude::*;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default().set(PhysicsInterpolationPlugin::interpolate_all()),
            PhysicsDebugPlugin,
        ))
        .init_resource::<input::PlayerBindings>()
        .init_resource::<input::PlayerInput>()
        .add_systems(
            Startup,
            (setup, player::spawn, player::lock_cursor, hud::spawn).chain(),
        )
        .add_systems(PreUpdate, input::read_player_input)
        .add_systems(Update, (player::update_camera, hud::update_velocity_label))
        .add_systems(FixedUpdate, (player::move_player).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        RigidBody::Static,
        Collider::half_space(Vec3::Y),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
    ));

    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(3.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
