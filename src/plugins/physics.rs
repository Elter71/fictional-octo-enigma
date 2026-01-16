use bevy::prelude::*;

use crate::components::{Collider, Grounded, Platform, Player, Velocity};
use crate::resources::{GameSet, GameSettings};

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (apply_gravity, apply_velocity, check_collisions, update_coyote_timer)
                .chain()
                .in_set(GameSet::Physics),
        );
    }
}

fn apply_gravity(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut query: Query<(&mut Velocity, &Grounded), With<Player>>,
) {
    let Ok((mut velocity, grounded)) = query.single_mut() else {
        return;
    };

    if grounded.is_grounded {
        return;
    }

    let gravity_mult = if velocity.0.y < 0.0 {
        // Falling
        settings.fall_gravity_mult
    } else if velocity.0.y > 0.0 && !grounded.is_jumping {
        // Rising but released jump (short hop)
        settings.low_jump_gravity_mult
    } else {
        // Rising with jump held
        1.0
    };

    velocity.0.y -= settings.gravity * gravity_mult * time.delta_secs();
    velocity.0.y = velocity.0.y.max(-settings.max_fall_speed);
}

fn apply_velocity(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn check_collisions(
    mut player_query: Query<(&mut Transform, &mut Velocity, &mut Grounded, &Collider), With<Player>>,
    platform_query: Query<(&Transform, &Collider), (With<Platform>, Without<Player>)>,
) {
    let Ok((mut player_transform, mut velocity, mut grounded, player_collider)) =
        player_query.single_mut()
    else {
        return;
    };

    let was_grounded = grounded.is_grounded;
    grounded.is_grounded = false;

    let player_half = player_collider.size / 2.0;

    for (platform_transform, platform_collider) in &platform_query {
        let platform_half = platform_collider.size / 2.0;

        let player_min = Vec2::new(
            player_transform.translation.x - player_half.x,
            player_transform.translation.y - player_half.y,
        );
        let player_max = Vec2::new(
            player_transform.translation.x + player_half.x,
            player_transform.translation.y + player_half.y,
        );

        let platform_min = Vec2::new(
            platform_transform.translation.x - platform_half.x,
            platform_transform.translation.y - platform_half.y,
        );
        let platform_max = Vec2::new(
            platform_transform.translation.x + platform_half.x,
            platform_transform.translation.y + platform_half.y,
        );

        if player_max.x > platform_min.x
            && player_min.x < platform_max.x
            && player_max.y > platform_min.y
            && player_min.y < platform_max.y
        {
            let overlap_x =
                (player_max.x.min(platform_max.x) - player_min.x.max(platform_min.x)).abs();
            let overlap_y =
                (player_max.y.min(platform_max.y) - player_min.y.max(platform_min.y)).abs();

            if overlap_x < overlap_y {
                // Horizontal collision
                if player_transform.translation.x < platform_transform.translation.x {
                    player_transform.translation.x = platform_min.x - player_half.x;
                } else {
                    player_transform.translation.x = platform_max.x + player_half.x;
                }
                velocity.0.x = 0.0;
            } else {
                // Vertical collision
                if player_transform.translation.y < platform_transform.translation.y {
                    // Hit from below
                    player_transform.translation.y = platform_min.y - player_half.y;
                    velocity.0.y = 0.0;
                } else {
                    // Landing on top
                    player_transform.translation.y = platform_max.y + player_half.y;
                    velocity.0.y = 0.0;
                    grounded.is_grounded = true;
                }
            }
        }
    }

    // Start coyote time when leaving ground (walked off, not jumped)
    if was_grounded && !grounded.is_grounded && velocity.0.y <= 0.0 {
        // Keep coyote_timer, it was set when grounded
    }

    // Reset when grounded
    if grounded.is_grounded {
        grounded.is_jumping = false;
    }
}

fn update_coyote_timer(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut query: Query<&mut Grounded, With<Player>>,
) {
    let Ok(mut grounded) = query.single_mut() else {
        return;
    };

    if grounded.is_grounded {
        grounded.coyote_timer = settings.coyote_time;
    } else if grounded.coyote_timer > 0.0 {
        grounded.coyote_timer -= time.delta_secs();
    }
}
