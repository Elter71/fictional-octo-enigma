use bevy::prelude::*;

use crate::components::{AnimationSprites, AnimationState, Grounded, PlayerAnimation, PlayerInput, Velocity};
use crate::resources::GameSet;

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_sprites)
            .add_systems(
                Update,
                (update_animation_state, animate_sprite)
                    .chain()
                    .after(GameSet::PlayerLogic),
            );
    }
}

fn load_sprites(mut commands: Commands, asset_server: Res<AssetServer>) {
    let idle: Vec<Handle<Image>> = (0..=7)
        .map(|i| asset_server.load(format!("player/Player{:03}.png", i)))
        .collect();

    let running: Vec<Handle<Image>> = (8..=10)
        .map(|i| asset_server.load(format!("player/Player{:03}.png", i)))
        .collect();

    let jumping: Vec<Handle<Image>> = (14..=15)
        .map(|i| asset_server.load(format!("player/Player{:03}.png", i)))
        .collect();

    commands.insert_resource(AnimationSprites {
        idle,
        running,
        jumping,
    });
}

fn update_animation_state(
    mut query: Query<(&Velocity, &Grounded, &PlayerInput, &mut PlayerAnimation, &mut Sprite)>,
) {
    for (velocity, grounded, input, mut anim, mut sprite) in &mut query {
        let new_state = if !grounded.is_grounded {
            AnimationState::Jumping
        } else if input.move_direction.abs() > 0.1 || velocity.0.x.abs() > 10.0 {
            AnimationState::Running
        } else {
            AnimationState::Idle
        };

        if anim.state != new_state {
            anim.state = new_state;
            anim.current_frame = 0;
            anim.timer.reset();
        }

        // Flip sprite based on movement direction
        if velocity.0.x < -0.1 {
            sprite.flip_x = true;
        } else if velocity.0.x > 0.1 {
            sprite.flip_x = false;
        }
    }
}

fn animate_sprite(
    time: Res<Time>,
    sprites: Res<AnimationSprites>,
    mut query: Query<(&mut PlayerAnimation, &mut Sprite)>,
) {
    for (mut anim, mut sprite) in &mut query {
        anim.timer.tick(time.delta());

        if anim.timer.just_finished() {
            let frames = match anim.state {
                AnimationState::Idle => &sprites.idle,
                AnimationState::Running => &sprites.running,
                AnimationState::Jumping => &sprites.jumping,
            };

            anim.current_frame = (anim.current_frame + 1) % frames.len();
        }

        let frames = match anim.state {
            AnimationState::Idle => &sprites.idle,
            AnimationState::Running => &sprites.running,
            AnimationState::Jumping => &sprites.jumping,
        };

        if let Some(handle) = frames.get(anim.current_frame) {
            sprite.image = handle.clone();
        }
    }
}
