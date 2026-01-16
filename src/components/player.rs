use bevy::prelude::*;

#[derive(Component, Default)]
pub struct Player;

#[derive(Component)]
pub struct Velocity(pub Vec2);

impl Default for Velocity {
    fn default() -> Self {
        Self(Vec2::ZERO)
    }
}

#[derive(Component, Default)]
pub struct Grounded {
    pub is_grounded: bool,
    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub is_jumping: bool,
}

#[derive(Component, Default)]
pub struct PlayerInput {
    pub move_direction: f32,
    pub jump_pressed: bool,
    pub jump_just_pressed: bool,
}
