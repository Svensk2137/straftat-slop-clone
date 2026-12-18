use avian3d::prelude::*;
use bevy::prelude::*;

pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let concrete = materials.add(Color::srgb(0.24, 0.29, 0.34));
    let ramp_material = materials.add(Color::srgb(0.2, 0.52, 0.62));
    let steep_ramp_material = materials.add(Color::srgb(0.82, 0.68, 0.22));
    let stair_material = materials.add(Color::srgb(0.82, 0.48, 0.2));
    let platform_material = materials.add(Color::srgb(0.35, 0.62, 0.34));
    let wall_material = materials.add(Color::srgb(0.62, 0.3, 0.32));

    spawn_box(
        &mut commands,
        &mut meshes,
        &concrete,
        Vec3::new(40.0, 1.0, 40.0),
        Vec3::new(0.0, -0.5, 0.0),
        Quat::IDENTITY,
        "Arena floor",
    );

    for (position, size) in [
        (Vec3::new(0.0, 1.5, -20.0), Vec3::new(40.0, 3.0, 1.0)),
        (Vec3::new(0.0, 1.5, 20.0), Vec3::new(40.0, 3.0, 1.0)),
        (Vec3::new(-20.0, 1.5, 0.0), Vec3::new(1.0, 3.0, 40.0)),
        (Vec3::new(20.0, 1.5, 0.0), Vec3::new(1.0, 3.0, 40.0)),
    ] {
        spawn_box(
            &mut commands,
            &mut meshes,
            &concrete,
            size,
            position,
            Quat::IDENTITY,
            "Arena boundary",
        );
    }

    spawn_box(
        &mut commands,
        &mut meshes,
        &ramp_material,
        Vec3::new(6.0, 0.4, 5.0),
        Vec3::new(-8.0, 1.1, -5.0),
        Quat::from_rotation_z(-0.2),
        "Ramp",
    );

    let steep_ramp_length = 8.0;
    let steep_ramp_thickness = 0.4;
    let steep_ramp_angle = 40.0_f32.to_radians();
    let steep_ramp_center_y = steep_ramp_length * 0.5 * steep_ramp_angle.sin()
        + steep_ramp_thickness * 0.5 * steep_ramp_angle.cos();
    spawn_box(
        &mut commands,
        &mut meshes,
        &steep_ramp_material,
        Vec3::new(steep_ramp_length, steep_ramp_thickness, 5.0),
        Vec3::new(8.0, steep_ramp_center_y, -12.0),
        Quat::from_rotation_z(-steep_ramp_angle),
        "Steep walkable ramp",
    );

    for step in 0..5 {
        let height = 0.35 * (step + 1) as f32;
        spawn_box(
            &mut commands,
            &mut meshes,
            &stair_material,
            Vec3::new(1.4, height, 3.0),
            Vec3::new(5.0 + step as f32 * 1.4, height * 0.5, -6.0),
            Quat::IDENTITY,
            "Stair",
        );
    }

    for (position, size) in [
        (Vec3::new(7.0, 0.35, 1.0), Vec3::new(3.0, 0.7, 3.0)),
        (Vec3::new(12.0, 0.7, 1.0), Vec3::new(3.0, 1.4, 3.0)),
        (Vec3::new(17.0, 1.05, 1.0), Vec3::new(3.0, 2.1, 3.0)),
        (Vec3::new(-2.0, 1.0, 9.0), Vec3::new(5.0, 2.0, 0.6)),
    ] {
        spawn_box(
            &mut commands,
            &mut meshes,
            &platform_material,
            size,
            position,
            Quat::IDENTITY,
            "Jump platform",
        );
    }

    spawn_box(
        &mut commands,
        &mut meshes,
        &wall_material,
        Vec3::new(4.0, 2.5, 0.7),
        Vec3::new(-8.0, 1.25, 7.0),
        Quat::IDENTITY,
        "Jump wall",
    );

    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(3.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    size: Vec3,
    position: Vec3,
    rotation: Quat,
    name: &'static str,
) {
    commands.spawn((
        Name::new(name),
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(material.clone()),
        Transform {
            translation: position,
            rotation,
            ..default()
        },
    ));
}
