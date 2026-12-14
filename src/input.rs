use bevy::prelude::*;

#[derive(Resource)]
pub struct PlayerBindings {
    pub forward: KeyCode,
    pub backward: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub jump: KeyCode,
}

impl Default for PlayerBindings {
    fn default() -> Self {
        Self {
            forward: KeyCode::KeyW,
            backward: KeyCode::KeyS,
            left: KeyCode::KeyA,
            right: KeyCode::KeyD,
            jump: KeyCode::Space,
        }
    }
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub movement: Vec2,
    pub jump: bool,
}

pub fn read_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    bindings: Res<PlayerBindings>,
    mut player_input: ResMut<PlayerInput>,
) {
    let horizontal =
        i8::from(keyboard.pressed(bindings.right)) - i8::from(keyboard.pressed(bindings.left));
    let forward = i8::from(keyboard.pressed(bindings.forward))
        - i8::from(keyboard.pressed(bindings.backward));

    player_input.movement = Vec2::new(horizontal as f32, forward as f32).normalize_or_zero();
    player_input.jump = keyboard.pressed(bindings.jump);
}
