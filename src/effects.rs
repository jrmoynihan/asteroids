use bon::{Builder, bon, builder};
use macroquad::prelude::*;
use macroquad::{color::Color, math::Vec2, shapes::draw_circle_lines};
use std::f32;
use std::f32::consts::TAU;

use crate::helpers::{draw_local_triangle, random_screen_pos};

#[derive(Builder)]
pub struct ShockwaveRing {
    #[builder(default = Vec2::default())]
    pub position: Vec2,
    #[builder(default = 0.0)]
    pub timer: f32,
    #[builder(default = 0.25)]
    pub duration: f32,
    #[builder(default = 90.0)]
    pub max_radius: f32,
    #[builder(default = SKYBLUE)]
    pub color: Color,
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
            Color::new(self.color.r, self.color.g, self.color.b, self.color.a - t),
        )
    }
}

#[derive(Clone, Debug, Copy)]
pub enum ParticleShape {
    Circle,
    Square,
    Triangle,
}

#[derive(Clone, Debug, Copy, bon::Builder)]
pub struct Particle {
    #[builder(default = random_screen_pos())]
    pub pos: Vec2,
    #[builder(default = Vec2::ZERO)]
    pub vel: Vec2,
    #[builder(default = 0.0)]
    pub age: f32,
    #[builder(default = f32::MAX)]
    pub lifetime: f32,
    #[builder(default = 1.0)]
    pub size: f32,
    #[builder(default = WHITE)]
    pub color: Color,
    /// Velocity retention factor per second (1.0 = no drag, 0.12 = strong drag, sparks burst fast and slow down gracefully)
    #[builder(default = 0.12)]
    pub drag: f32,
    #[builder(default = ParticleShape::Circle)]
    pub shape: ParticleShape,
}

#[bon::bon]
impl Particle {
    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        // Note: 1.0_f32.powf(dt) == 1.0, so drag = 1.0 means zero deceleration.
        self.vel *= self.drag.powf(dt);
        self.pos += self.vel * dt;
    }

    pub fn is_alive(&self) -> bool {
        self.age < self.lifetime
    }

    pub fn draw(&self) {
        let t = (self.age / self.lifetime).clamp(0.0, 1.0);
        let alpha = 1.0 - t;
        let color = Color::new(self.color.r, self.color.g, self.color.b, alpha);
        let radius = self.size * (1.0 - 0.5 * t);
        match self.shape {
            ParticleShape::Circle => draw_circle(self.pos.x, self.pos.y, radius, color),
            ParticleShape::Square => {
                draw_rectangle(self.pos.x, self.pos.y, self.size, self.size, color)
            }
            ParticleShape::Triangle => {
                let rot = Vec2::from_angle(self.vel.to_angle());
                let eq_hypot = f32::sqrt(3.0) / 2.0;
                let tri_bottom = -self.size / 2.0;
                let v1 = vec2(0.0, self.size);
                let v2 = vec2(-self.size * eq_hypot, tri_bottom);
                let v3 = vec2(self.size * eq_hypot, tri_bottom);
                let verts: [Vec2; 3] = [v1, v2, v3];
                draw_local_triangle(self.pos, rot, verts, 1.0, 1.0, color)
            }
        }
    }
    #[builder]
    pub fn spawn_with_variance(
        #[builder(default = random_screen_pos())] origin: Vec2,
        #[builder(default = (50.0, 150.0))] speed_range: (f32, f32),
        #[builder(default = WHITE)] color: Color,
        #[builder(default = (0.0, TAU))] angle_range: (f32, f32),
        #[builder(default = (0.25, 0.55))] lifetime_range: (f32, f32),
        #[builder(default = (1.5, 3.5))] size_range: (f32, f32),
        #[builder(default = 0.12)] drag: f32,
        #[builder(default = ParticleShape::Circle)] shape: ParticleShape,
    ) -> Self {
        let angle = rand::gen_range(angle_range.0, angle_range.1);
        let speed = rand::gen_range(speed_range.0, speed_range.1);

        Self {
            pos: origin,
            vel: Vec2::from_angle(angle) * speed,
            age: 0.0,
            lifetime: rand::gen_range(lifetime_range.0, lifetime_range.1),
            size: rand::gen_range(size_range.0, size_range.1),
            color,
            drag,
            shape,
        }
    }

    /// Spawns a radial burst of sparks (for asteroid breaks, shatters, and player hits).
    #[builder]
    pub fn spawn_burst(
        particles: &mut Vec<Particle>,
        origin: Vec2,
        count: usize,
        #[builder(default = (50.0, 150.0))] speed_range: (f32, f32),
        #[builder(default = WHITE)] color: Color,
        #[builder(default = (0.0, TAU))] angle_range: (f32, f32),
        #[builder(default = (0.25, 0.55))] lifetime_range: (f32, f32),
        #[builder(default = (1.5, 3.5))] size_range: (f32, f32),
        #[builder(default = 0.12)] drag: f32,
    ) {
        for _ in 0..count {
            let p = Particle::spawn_with_variance()
                .origin(origin)
                .speed_range(speed_range)
                .color(color)
                .angle_range(angle_range)
                .lifetime_range(lifetime_range)
                .size_range(size_range)
                .drag(drag)
                .call();
            particles.push(p);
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
        cam.zoom.y = -cam.zoom.y;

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
