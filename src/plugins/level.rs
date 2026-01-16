use bevy::prelude::*;

use crate::components::{Collider, Platform};

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_level);
    }
}

fn spawn_level(mut commands: Commands) {
    // Ground platform
    spawn_platform(&mut commands, 0.0, -200.0, 800.0, 40.0, Color::srgb(0.4, 0.4, 0.4));

    // Floating platforms - adjusted for higher jump
    spawn_platform(&mut commands, -250.0, -50.0, 150.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, 150.0, 80.0, 180.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, -100.0, 220.0, 120.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, 280.0, 300.0, 140.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, -300.0, 400.0, 100.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, 50.0, 500.0, 200.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, -200.0, 620.0, 150.0, 20.0, Color::srgb(0.5, 0.4, 0.3));
    spawn_platform(&mut commands, 200.0, 720.0, 180.0, 20.0, Color::srgb(0.5, 0.4, 0.3));

    // Walls
    spawn_platform(&mut commands, -420.0, 200.0, 40.0, 1000.0, Color::srgb(0.35, 0.35, 0.35));
    spawn_platform(&mut commands, 420.0, 200.0, 40.0, 1000.0, Color::srgb(0.35, 0.35, 0.35));
}

fn spawn_platform(commands: &mut Commands, x: f32, y: f32, width: f32, height: f32, color: Color) {
    commands.spawn((
        Sprite {
            color,
            custom_size: Some(Vec2::new(width, height)),
            ..default()
        },
        Transform::from_xyz(x, y, 0.0),
        Platform,
        Collider::new(width, height),
    ));
}
