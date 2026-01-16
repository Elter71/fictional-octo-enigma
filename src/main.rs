mod components;
mod plugins;
mod resources;

use bevy::prelude::*;

use plugins::{AnimationPlugin, CameraPlugin, LevelPlugin, PhysicsPlugin, PlayerPlugin};
use resources::{GameSet, GameSettings};

fn main() {
    let settings = GameSettings::default();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Platformer".to_string(),
                resolution: (settings.window_width as u32, settings.window_height as u32).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.85, 0.9, 0.95)))
        .insert_resource(settings)
        // Configure system set ordering: Input -> Physics -> PlayerLogic -> Camera
        .configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Physics,
                GameSet::PlayerLogic,
                GameSet::Camera,
            )
                .chain(),
        )
        // Game plugins
        .add_plugins((
            PlayerPlugin,
            PhysicsPlugin,
            CameraPlugin,
            LevelPlugin,
            AnimationPlugin,
        ))
        .run();
}
