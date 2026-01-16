use bevy::prelude::*;

#[derive(Resource)]
pub struct GameSettings {
    // Window
    pub window_width: f32,
    pub window_height: f32,

    // Player size
    pub player_width: f32,
    pub player_height: f32,

    // Movement
    pub move_speed: f32,
    pub acceleration: f32,
    pub deceleration: f32,
    pub air_acceleration_mult: f32,

    // Jump
    pub jump_force: f32,
    pub gravity: f32,
    pub fall_gravity_mult: f32,
    pub low_jump_gravity_mult: f32,
    pub max_fall_speed: f32,

    // Coyote time & jump buffer
    pub coyote_time: f32,
    pub jump_buffer_time: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            // Window
            window_width: 1280.0,
            window_height: 720.0,

            // Player size (sprite is 300x255)
            player_width: 90.0,
            player_height: 76.5,

            // Movement
            move_speed: 320.0,
            acceleration: 2000.0,
            deceleration: 2600.0,
            air_acceleration_mult: 0.7,

            // Jump - increased for better feel
            jump_force: 680.0,
            gravity: 1400.0,
            fall_gravity_mult: 1.6,
            low_jump_gravity_mult: 2.8,
            max_fall_speed: 700.0,

            // Coyote time & jump buffer
            coyote_time: 0.12,
            jump_buffer_time: 0.1,
        }
    }
}
