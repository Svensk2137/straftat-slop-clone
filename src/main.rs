mod dev_map;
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
            (
                dev_map::spawn,
                player::spawn,
                player::lock_cursor,
                hud::spawn,
            )
                .chain(),
        )
        .add_systems(PreUpdate, input::read_player_input)
        .add_systems(Update, (player::update_camera, hud::update_velocity_label))
        .add_systems(FixedUpdate, (player::move_player).chain())
        .run();
}
