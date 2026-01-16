use bevy::prelude::*;

#[derive(Component)]
pub struct Collider {
    pub size: Vec2,
}

impl Collider {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            size: Vec2::new(width, height),
        }
    }
}

#[derive(Component, Default)]
pub struct Platform;
