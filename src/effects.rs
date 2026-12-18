use macroquad::{color::Color, math::Vec2, shapes::draw_circle_lines};

pub struct ShockwaveRing {
    pub position: Vec2,
    pub timer: f32,
    pub duration: f32,
    pub max_radius: f32,
}

impl ShockwaveRing {
    pub fn new() {}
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
