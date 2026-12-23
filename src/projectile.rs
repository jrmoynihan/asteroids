use crate::{
    body::MovingBody,
    collision::{Collidable, Collider},
};
use bon::{Builder, bon, builder};
use macroquad::prelude::*;

pub const BULLET_SPEED: f32 = 560.0;
pub const BULLET_LIFETIME: f32 = 1.1; // seconds
pub const BULLET_RADIUS: f32 = 3.0;

pub struct Projectile {
    pub body: MovingBody,
    pub lifetime: f32,
    pub hits_left: u32,
    pub explosive: bool,
    pub color: Color,
    pub radius: f32,
    collider: Collider,
}

#[bon::bon]
impl Projectile {
    /// Spawns at `spawn_pos` (ship's nose) inheriting ship momentum.
    #[builder]
    pub fn new(
        spawn_position: Vec2,
        angle: f32,
        #[builder(default = 1)] hits_left: u32,
        #[builder(default = BULLET_RADIUS)] radius: f32,
        #[builder(default = BULLET_SPEED)] speed: f32,
        #[builder(default = BULLET_LIFETIME)] lifetime: f32,
        #[builder(default = YELLOW)] color: Color,
        #[builder(default)] added_velocity: Vec2,
        #[builder(default = false)] explosive: bool,
        #[builder(default = Collider::Circle { radius })] collider: Collider,
    ) -> Self {
        let body = MovingBody::builder()
            .position(spawn_position)
            .angle(angle)
            .velocity(added_velocity + Vec2::from_angle(angle) * speed)
            .build();

        Self {
            body,
            lifetime,
            hits_left,
            explosive,
            collider,
            color,
            radius,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.body.integrate_position(dt);
        self.body.clamp_wrapped_position_to_screen();
        self.lifetime -= dt;
    }

    pub fn draw(&self) {
        self.body.for_each_wrapped_pos(self.radius, |pos| {
            draw_circle(pos.x, pos.y, self.radius, self.color);
        });
    }
}

impl Collidable for Projectile {
    fn position(&self) -> Vec2 {
        self.body.position
    }
    fn collider(&self) -> Collider {
        self.collider
    }
}
