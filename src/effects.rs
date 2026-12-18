use macroquad::prelude::*;
use macroquad::{color::Color, math::Vec2, shapes::draw_circle_lines};
use std::f32::consts::TAU;

pub struct ShockwaveRing {
    pub position: Vec2,
    pub timer: f32,
    pub duration: f32,
    pub max_radius: f32,
}

impl ShockwaveRing {
    pub fn update(&mut self, dt: f32) {
        self.timer += dt;
    }
    pub fn draw(&self) {
        let t = self.timer / self.duration; // (0.0..=1.0)
        let radius = self.max_radius * (1.0 - (1.0 - t).powi(2));
        draw_circle_lines(
            self.position.x,
            self.position.y,
            radius,
            2.5 * (1.0 - t),
            Color::new(0.4, 0.9, 1.0, 1.0 - t),
        )
    }
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: f32,
    pub lifetime: f32,
    pub size: f32,
    pub color: Color,
}

impl Particle {
    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        // Exponential drag so sparks burst fast and slow down gracefully
        self.vel *= 0.12_f32.powf(dt);
        self.pos += self.vel * dt;
    }

    pub fn is_alive(&self) -> bool {
        self.age < self.lifetime
    }

    pub fn draw(&self) {
        let t = (self.age / self.lifetime).clamp(0.0, 1.0);
        let alpha = 1.0 - t;
        let radius = self.size * (1.0 - 0.5 * t);
        let c = Color::new(self.color.r, self.color.g, self.color.b, alpha);
        draw_circle(self.pos.x, self.pos.y, radius, c);
    }
    pub fn spawn(
        origin: Vec2,
        speed_range: (f32, f32),
        color: Color,
        angle_range: Option<(f32, f32)>,
        lifetime_range: Option<(f32, f32)>,
        size_range: Option<(f32, f32)>,
    ) -> Particle {
        let default_angle_range = (0.0, TAU); // default, in a circle
        let default_lifetime_range = (0.25, 0.55);
        let default_size_range = (1.5, 3.5);

        let (angle_min, angle_max) = angle_range.unwrap_or(default_angle_range);
        let (life_min, life_max) = lifetime_range.unwrap_or(default_lifetime_range);
        let (size_min, size_max) = size_range.unwrap_or(default_size_range);

        let angle = rand::gen_range(angle_min, angle_max);
        let speed = rand::gen_range(speed_range.0, speed_range.1);
        Particle {
            pos: origin,
            vel: Vec2::from_angle(angle) * speed,
            age: 0.0,
            lifetime: rand::gen_range(life_min, life_max),
            size: rand::gen_range(size_min, size_max),
            color,
        }
    }

    /// Spawns a radial burst of sparks (for asteroid breaks, shatters, and player hits).
    pub fn spawn_burst(
        particles: &mut Vec<Particle>,
        origin: Vec2,
        count: usize,
        speed_range: (f32, f32),
        color: Color,
        angle_range: Option<(f32, f32)>,
        lifetime_range: Option<(f32, f32)>,
        size_range: Option<(f32, f32)>,
    ) {
        for _ in 0..count {
            particles.push(Particle::spawn(
                origin,
                speed_range,
                color,
                angle_range,
                lifetime_range,
                size_range,
            ))
        }
    }
}

pub struct CameraShake {
    pub trauma: f32,
    pub max_offset: f32,
    pub max_rotation_deg: f32,
    pub decay_per_sec: f32,
}

impl CameraShake {
    pub fn new() -> Self {
        Self {
            trauma: 0.0,
            max_offset: 14.0,
            max_rotation_deg: 2.0,
            decay_per_sec: 2.2,
        }
    }

    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }

    pub fn update(&mut self, dt: f32) {
        self.trauma = (self.trauma - self.decay_per_sec * dt).max(0.0);
    }

    /// Builds a world-space Camera2D with squared-trauma shake applied.
    pub fn build_camera(&self) -> Camera2D {
        let mut cam =
            Camera2D::from_display_rect(Rect::new(0.0, 0.0, screen_width(), screen_height()));

        if self.trauma > 0.0 {
            let shake = self.trauma * self.trauma; // Quadratic falloff
            let ox = rand::gen_range(-1.0, 1.0) * self.max_offset * shake;
            let oy = rand::gen_range(-1.0, 1.0) * self.max_offset * shake;
            let rot = rand::gen_range(-1.0, 1.0) * self.max_rotation_deg * shake;

            cam.target += vec2(ox, oy);
            cam.rotation = rot;
        }
        cam
    }
}
