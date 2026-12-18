use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;

use crate::player::{Player, PlayerMovementMode};

#[derive(Component)]
pub struct VelocityLabel;

pub fn spawn(mut commands: Commands) {
    commands.spawn((
        Text::new("Velocity: 0.0 u/s"),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(24),
            justify_content: JustifyContent::Center,
            ..default()
        },
        VelocityLabel,
    ));
}

pub fn update_velocity_label(
    player: Single<(&LinearVelocity, &PlayerMovementMode), With<Player>>,
    mut label: Single<&mut Text, With<VelocityLabel>>,
) {
    let (velocity, movement_mode) = player.into_inner();
    let speed = Vec3::new(velocity.x, velocity.y, velocity.z).length();

    let state = match movement_mode {
        PlayerMovementMode::Grounded => "Grounded",
        PlayerMovementMode::Airborne => "Airborne",
    };

    label.0 = format!("Velocity: {speed:.1} u/s | {state} | vy: {:.2}", velocity.y);
}
