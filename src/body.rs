use macroquad::prelude::*;
use std::{f32::consts::FRAC_PI_2, f64::consts::PI};

#[derive(Debug, Clone, Copy, Default)]
pub struct MovingBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub angle: f32, //in radians
    /// Max velocity (pixels per second).
    /// (`max velocity/FPS` must be less than the object's radius to prevent "tunneling" where an object can go through another in under a frame).
    /// E.g. at 60 fps, the max velocity must be less than 660 for an 11px object (660/60 = 11)
    pub max_velocity: Option<f32>,
}

impl MovingBody {
    pub fn new(start_pos: Vec2, max_velocity: Option<f32>) -> Self {
        Self {
            position: start_pos,
            velocity: Vec2::ZERO,
            angle: -FRAC_PI_2, // Point straight up
            max_velocity,
        }
    }
    pub fn apply_acceleration(&mut self, accel: Vec2, dt: f32) {
        self.velocity += accel * dt;
    }
    pub fn apply_impulse(&mut self, impulse: Vec2) {
        self.velocity += impulse;
    }
    pub fn forward_vector(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }
    pub fn rear_vector(&self) -> Vec2 {
        Vec2::from_angle(self.angle + std::f32::consts::PI)
    }
    pub fn integrate_position(&mut self, dt: f32) {
        self.position += self.velocity * dt;
    }
    pub fn clamp_wrapped_x_position_to_screen(&mut self) {
        self.position.x = self.position.x.rem_euclid(screen_width());
    }
    pub fn clamp_wrapped_y_position_to_screen(&mut self) {
        self.position.y = self.position.y.rem_euclid(screen_height());
    }
    pub fn clamp_wrapped_position_to_screen(&mut self) {
        self.clamp_wrapped_x_position_to_screen();
        self.clamp_wrapped_y_position_to_screen();
    }
    pub fn apply_drag(&mut self, drag_per_sec: f32, dt: f32) {
        self.velocity *= drag_per_sec.powf(dt);
    }
    pub fn clamp_max_velocity(&mut self) {
        let Some(max) = self.max_velocity else { return };
        self.velocity = self.velocity.clamp_length_max(max);
    }
    pub fn for_each_wrapped_pos(&self, visual_radius: f32, mut f: impl FnMut(Vec2)) {
        let w = screen_width();
        let h = screen_height();

        let x_wrap = if self.position.x < visual_radius {
            Some(w)
        } else if self.position.x > w - visual_radius {
            Some(-w)
        } else {
            None
        };

        let y_wrap = if self.position.y < visual_radius {
            Some(h)
        } else if self.position.y > h - visual_radius {
            Some(-h)
        } else {
            None
        };

        // Always draw at the real position
        f(self.position);

        // Draw horizontal, vertical, and diagonal corner ghosts only when needed
        if let Some(ox) = x_wrap {
            f(self.position + vec2(ox, 0.0));
        }
        if let Some(oy) = y_wrap {
            f(self.position + vec2(0.0, oy));
        }
        if let (Some(ox), Some(oy)) = (x_wrap, y_wrap) {
            f(self.position + vec2(ox, oy));
        }
    }
}
