use macroquad::{
    color::Color,
    math::Vec2,
    shapes::draw_circle_lines,
    window::{screen_height, screen_width},
};

#[derive(Debug, Clone, Copy)]
pub enum Collider {
    Circle { radius: f32 },
    // Later, when you actually need them:
    // Aabb { half_extents: Vec2 },
}

impl Collider {
    pub fn intersects(self, pos_a: Vec2, other: Collider, pos_b: Vec2) -> bool {
        match (self, other) {
            (Collider::Circle { radius: r1 }, Collider::Circle { radius: r2 }) => {
                // wrapped circle-vs-circle check
                let w = screen_width();
                let h = screen_height();

                let mut dx = (pos_a.x - pos_b.x).abs();
                if dx > w * 0.5 {
                    dx = w - dx;
                }

                let mut dy = (pos_a.y - pos_b.y).abs();
                if dy > h * 0.5 {
                    dy = h - dy;
                }

                let sum_r = r1 + r2;
                dx * dx + dy * dy < sum_r * sum_r
            }
        }
    }
    pub fn draw_debug(self, pos: Vec2, color: Color) {
        match self {
            Collider::Circle { radius } => {
                draw_circle_lines(pos.x, pos.y, radius, 1.0, color);
            }
        }
    }
}

pub trait Collidable {
    fn position(&self) -> Vec2;
    fn collider(&self) -> Collider;

    fn collides_with(&self, other: &impl Collidable) -> bool {
        self.collider()
            .intersects(self.position(), other.collider(), other.position())
    }
}
