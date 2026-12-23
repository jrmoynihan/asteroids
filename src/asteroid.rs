use bon::{Builder, bon, builder};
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

#[bon]
impl Asteroid {
    #[builder]
    pub fn new(
        pos: Vec2,
        size: AsteroidSize,
        #[builder(default = rand::gen_range(-1.8, 1.8))] spin_speed: f32,
        #[builder(default = Vec2::new(50.0, 100.0))] velocity: Vec2,
        #[builder(default = rand::gen_range(8, 13))] vertex_count: usize,
    ) -> Self {
        let base_r = size.base_radius();
        let body = MovingBody::builder()
            .position(pos)
            .velocity(velocity)
            .angle(rand::gen_range(0.0, TAU))
            .build();

        // Generate a jagged closed polygon in local space
        let mut vertices = Vec::with_capacity(vertex_count);
        for i in 0..vertex_count {
            let theta = (i as f32 / vertex_count as f32) * TAU;
            let jitter = rand::gen_range(0.75, 1.15);
            vertices.push(Vec2::from_angle(theta) * (base_r * jitter));
        }

        Self {
            body,
            size,
            spin_speed,
            visual_radius: base_r * 1.2, // so ghost wrapping never clips a jagged spike
            vertices,
            alive: true,
            collider: Collider::Circle {
                radius: (base_r * 0.9),
            }, // slightly forgiving for the player, generous for bullets,
        }
    }

    /// Spawns an asteroid with a random direction and speed for its size.
    pub fn spawn_random(pos: Vec2, size: AsteroidSize, wave: u32) -> Self {
        let dir = Vec2::from_angle(rand::gen_range(0.0, TAU));
        let (min_s, max_s) = size.speed_range();
        let speed_scale = (1.0 + (wave - 1) as f32 * 0.08);
        let scaled_min_s = min_s * speed_scale;
        let scaled_max_s = max_s * speed_scale;
        let speed = rand::gen_range(scaled_min_s, scaled_max_s);
        Self::builder()
            .pos(pos)
            .size(size)
            .velocity(dir * speed)
            .build()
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

        let angles = match self.size {
            AsteroidSize::Large => vec![-0.60_f32, 0.60_f32], // ~±31.5 degrees from impact line
            AsteroidSize::Medium => vec![-0.50_f32, 0.0f32, 0.50_f32],
            AsteroidSize::Small => vec![],
        };
        angles
            .into_iter()
            .map(|spread| {
                let jitter = rand::gen_range(-0.25, 0.25);
                let dir = Vec2::from_angle(spread + jitter).rotate(base_dir);
                let speed = rand::gen_range(min_s, max_s);
                Asteroid::builder()
                    .pos(self.body.position)
                    .size(child_size)
                    .velocity(dir * speed)
                    .build()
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
            ORANGE,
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

pub fn spawn_wave(wave: u32, ship_pos: Vec2, seed: Option<u64>) -> Vec<Asteroid> {
    if let Some(run_seed) = seed {
        // Mix run_seed and wave number so Wave 1, 2, 3... each get a distinct,
        // 100% reproducible layout regardless of how many shots/particles happened earlier.
        let wave_seed = run_seed ^ (wave as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        rand::srand(wave_seed);
    }

    // Wave 1 = 4 Large asteroids, +1 each wave (capped at 10 so screen stays readable)
    let count = (4 + wave).min(10);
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

        wave_asteroids.push(Asteroid::spawn_random(spawn_pos, size, wave));
    }

    wave_asteroids
}
