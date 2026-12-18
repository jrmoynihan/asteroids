use crate::{
    body::MovingBody,
    collision::{Collidable, Collider},
};
use macroquad::prelude::*;

const BULLET_SPEED: f32 = 560.0;
const BULLET_LIFETIME: f32 = 1.1; // seconds
const BULLET_RADIUS: f32 = 3.0;

pub struct Projectile {
    pub body: MovingBody,
    pub lifetime: f32,
    pub alive: bool,
    collider: Collider,
}

impl Projectile {
    /// Spawns at `spawn_pos` (ship's nose) inheriting ship momentum.
    pub fn new(
        spawn_pos: Vec2,
        angle: f32,
        added_velocity: Option<Vec2>,
        collider: Option<Collider>,
    ) -> Self {
        let mut body = MovingBody::new(spawn_pos, None);
        body.angle = angle;
        body.velocity =
            added_velocity.unwrap_or(Vec2::default()) + Vec2::from_angle(angle) * BULLET_SPEED;

        Self {
            body,
            lifetime: BULLET_LIFETIME,
            alive: true,
            collider: collider.unwrap_or(Collider::Circle {
                radius: (BULLET_RADIUS),
            }),
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.body.integrate_position(dt);
        self.body.clamp_wrapped_position_to_screen();

        self.lifetime -= dt;
        if self.lifetime <= 0.0 {
            self.alive = false;
        }
    }

    pub fn draw(&self) {
        self.body.for_each_wrapped_pos(BULLET_RADIUS, |pos| {
            draw_circle(pos.x, pos.y, BULLET_RADIUS, YELLOW);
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
