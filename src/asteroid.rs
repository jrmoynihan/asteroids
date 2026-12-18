use macroquad::prelude::*;
use std::f32::consts::TAU;

use crate::{
    body::MovingBody,
    collision::{Collidable, Collider},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsteroidSize {
    Large,
    Medium,
    Small,
}

impl AsteroidSize {
    pub fn base_radius(self) -> f32 {
        match self {
            AsteroidSize::Large => 44.0,
            AsteroidSize::Medium => 24.0,
            AsteroidSize::Small => 13.0,
        }
    }

    pub fn speed_range(self) -> (f32, f32) {
        match self {
            AsteroidSize::Large => (55.0, 95.0),
            AsteroidSize::Medium => (90.0, 145.0),
            AsteroidSize::Small => (135.0, 210.0),
        }
    }

    pub fn next_smaller(self) -> Option<Self> {
        match self {
            AsteroidSize::Large => Some(AsteroidSize::Medium),
            AsteroidSize::Medium => Some(AsteroidSize::Small),
            AsteroidSize::Small => None,
        }
    }
}

pub struct Asteroid {
    pub body: MovingBody,
    pub size: AsteroidSize,
    pub spin_speed: f32,
    pub visual_radius: f32,
    pub vertices: Vec<Vec2>, // Local-space offsets around (0, 0)
    pub alive: bool,
    pub collider: Collider,
}

impl Asteroid {
    pub fn new(pos: Vec2, size: AsteroidSize, velocity: Option<Vec2>) -> Self {
        let base_r = size.base_radius();
        let mut body = MovingBody::new(pos, None);
        body.velocity = velocity.unwrap_or(Vec2::new(50.0, 100.0));
        body.angle = rand::gen_range(0.0, TAU);

        // Generate a jagged closed polygon in local space
        let vertex_count = rand::gen_range(8, 13);
        let mut vertices = Vec::with_capacity(vertex_count);
        for i in 0..vertex_count {
            let theta = (i as f32 / vertex_count as f32) * TAU;
            let jitter = rand::gen_range(0.75, 1.15);
            vertices.push(Vec2::from_angle(theta) * (base_r * jitter));
        }

        Self {
            body,
            size,
            spin_speed: rand::gen_range(-1.8, 1.8),
            visual_radius: base_r * 1.2, // so ghost wrapping never clips a jagged spike
            vertices,
            alive: true,
            collider: Collider::Circle {
                radius: (base_r * 0.9),
            }, // slightly forgiving for the player, generous for bullets,
        }
    }

    /// Spawns an asteroid with a random direction and speed for its size.
    pub fn spawn_random(pos: Vec2, size: AsteroidSize) -> Self {
        let dir = Vec2::from_angle(rand::gen_range(0.0, TAU));
        let (min_s, max_s) = size.speed_range();
        let speed = rand::gen_range(min_s, max_s);
        Self::new(pos, size, Some(dir * speed))
    }

    /// Fractures this asteroid into 2 smaller children scattering at ±angle
    /// relative to the incoming bullet's direction (feels much more physical
    /// than purely random scatter).
    pub fn split(&self, impact_dir: Vec2) -> Vec<Asteroid> {
        let Some(child_size) = self.size.next_smaller() else {
            return Vec::new();
        };

        let (min_s, max_s) = child_size.speed_range();
        let base_dir = impact_dir.normalize_or_zero();

        [-0.65_f32, 0.65_f32] // ~±37 degrees from impact line
            .into_iter()
            .map(|spread| {
                let jitter = rand::gen_range(-0.25, 0.25);
                let dir = Vec2::from_angle(spread + jitter).rotate(base_dir);
                let speed = rand::gen_range(min_s, max_s);
                Asteroid::new(self.body.position, child_size, Some(dir * speed))
            })
            .collect()
    }

    pub fn update(&mut self, dt: f32) {
        self.body.angle += self.spin_speed * dt;
        self.body.integrate_position(dt);
        self.body.clamp_wrapped_position_to_screen();
    }

    pub fn draw(&self, debug: bool) {
        let rot = Vec2::from_angle(self.body.angle);

        self.body.for_each_wrapped_pos(self.visual_radius, |pos| {
            let count = self.vertices.len();
            for i in 0..count {
                let a = pos + rot.rotate(self.vertices[i]);
                let b = pos + rot.rotate(self.vertices[(i + 1) % count]);
                draw_line(a.x, a.y, b.x, b.y, 2.0, LIGHTGRAY);
            }

            if debug {
                self.collider.draw_debug(pos, RED);
            }
        });
    }
    pub fn flash(&self) {
        draw_circle(
            self.body.position.x,
            self.body.position.y,
            self.visual_radius,
            RED,
        );
    }
}

impl Collidable for Asteroid {
    fn position(&self) -> Vec2 {
        self.body.position
    }
    fn collider(&self) -> Collider {
        self.collider
    }
}

pub const SAFE_SPAWN_RADIUS: f32 = 180.0;

pub fn spawn_wave(wave: u32, ship_pos: Vec2) -> Vec<Asteroid> {
    // Wave 1 = 4 Large asteroids, +1 each wave (capped at 10 so screen stays readable)
    let count = (3 + wave).min(10);
    let safe_zone = Collider::Circle {
        radius: SAFE_SPAWN_RADIUS,
    };
    let mut wave_asteroids = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let size = AsteroidSize::Large;
        let rock_collider = Collider::Circle {
            radius: size.base_radius(),
        };

        // Rejection sampling: pick random points until outside the ship's safe zone
        let mut spawn_pos = vec2(
            (ship_pos.x + screen_width() * 0.5).rem_euclid(screen_width()),
            (ship_pos.y + screen_height() * 0.5).rem_euclid(screen_height()),
        );
        for _ in 0..32 {
            let candidate = vec2(
                rand::gen_range(0.0, screen_width()),
                rand::gen_range(0.0, screen_height()),
            );
            if !safe_zone.intersects(ship_pos, rock_collider, candidate) {
                spawn_pos = candidate;
                break;
            }
        }

        wave_asteroids.push(Asteroid::spawn_random(spawn_pos, size));
    }

    wave_asteroids
}
