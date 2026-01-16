use bevy::prelude::*;

use crate::components::{Collider, Grounded, Player, PlayerAnimation, PlayerInput, Velocity};
use crate::resources::{GameSet, GameSettings};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, read_input.in_set(GameSet::Input))
            .add_systems(
                Update,
                (handle_movement, handle_jump).chain().in_set(GameSet::PlayerLogic),
            );
    }
}

fn spawn_player(mut commands: Commands, settings: Res<GameSettings>, asset_server: Res<AssetServer>) {
    commands.spawn((
        Sprite {
            image: asset_server.load("player/Player000.png"),
            custom_size: Some(Vec2::new(settings.player_width, settings.player_height)),
            ..default()
        },
        Transform::from_xyz(0.0, 100.0, 1.0),
        Player,
        Velocity::default(),
        Grounded::default(),
        PlayerInput::default(),
        PlayerAnimation::default(),
        Collider::new(settings.player_width, settings.player_height),
    ));
}

fn read_input(keyboard: Res<ButtonInput<KeyCode>>, mut query: Query<&mut PlayerInput, With<Player>>) {
    let Ok(mut input) = query.single_mut() else {
        return;
    };

    // Horizontal input
    input.move_direction = 0.0;
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        input.move_direction -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        input.move_direction += 1.0;
    }

    // Jump input
    input.jump_pressed =
        keyboard.pressed(KeyCode::Space) || keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp);
    input.jump_just_pressed = keyboard.just_pressed(KeyCode::Space)
        || keyboard.just_pressed(KeyCode::KeyW)
        || keyboard.just_pressed(KeyCode::ArrowUp);
}

fn handle_movement(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut query: Query<(&PlayerInput, &Grounded, &mut Velocity), With<Player>>,
) {
    let Ok((input, grounded, mut velocity)) = query.single_mut() else {
        return;
    };

    let accel = if grounded.is_grounded {
        settings.acceleration
    } else {
        settings.acceleration * settings.air_acceleration_mult
    };

    if input.move_direction != 0.0 {
        let target_speed = input.move_direction * settings.move_speed;
        velocity.0.x = move_towards(velocity.0.x, target_speed, accel * time.delta_secs());
    } else {
        let decel = if grounded.is_grounded {
            settings.deceleration
        } else {
            settings.deceleration * settings.air_acceleration_mult
        };
        velocity.0.x = move_towards(velocity.0.x, 0.0, decel * time.delta_secs());
    }
}

fn handle_jump(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut query: Query<(&PlayerInput, &mut Grounded, &mut Velocity), With<Player>>,
) {
    let Ok((input, mut grounded, mut velocity)) = query.single_mut() else {
        return;
    };

    // Update jump buffer
    if input.jump_just_pressed {
        grounded.jump_buffer_timer = settings.jump_buffer_time;
    }
    if grounded.jump_buffer_timer > 0.0 {
        grounded.jump_buffer_timer -= time.delta_secs();
    }

    // Try to jump
    let can_jump = grounded.coyote_timer > 0.0;
    let wants_jump = grounded.jump_buffer_timer > 0.0;

    if can_jump && wants_jump {
        velocity.0.y = settings.jump_force;
        grounded.is_jumping = true;
        grounded.coyote_timer = 0.0;
        grounded.jump_buffer_timer = 0.0;
    }

    // Variable jump height
    if !input.jump_pressed {
        grounded.is_jumping = false;
    }
}

fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + (target - current).signum() * max_delta
    }
}
