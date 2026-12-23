use crate::collision::{Collidable, Collider};
use macroquad::prelude::*;
use macroquad::rand::ChooseRandom;

const PICKUP_RADIUS: f32 = 15.0;
const PICKUP_LIFETIME: f32 = 12.0;
const ALL_PICKUPS: [PickupKind; 4] = [
    PickupKind::ExplosiveShot,
    PickupKind::HeavyCannon,
    PickupKind::Overdrive,
    PickupKind::RapidFire,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    RapidFire,
    Overdrive,
    ExplosiveShot,
    HeavyCannon,
}

impl PickupKind {
    pub fn random() -> Self {
        *ALL_PICKUPS
            .choose()
            .expect("should have a pickup to choose from")
    }

    pub fn color(self) -> Color {
        match self {
            Self::RapidFire => YELLOW,
            Self::Overdrive => LIME,
            Self::ExplosiveShot => RED,
            Self::HeavyCannon => MAGENTA,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RapidFire => "R",
            Self::Overdrive => "O",
            Self::ExplosiveShot => "E",
            Self::HeavyCannon => "H",
        }
    }
}

pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub lifetime: f32,
    pub age: f32,
    pub collider: Collider,
}

impl Pickup {
    pub fn new(pos: Vec2, kind: PickupKind) -> Self {
        Self {
            pos,
            kind,
            lifetime: PICKUP_LIFETIME,
            age: 0.0,
            collider: Collider::Circle {
                radius: PICKUP_RADIUS,
            },
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        self.lifetime -= dt;
    }

    pub fn draw(&self) {
        // Blink fast during the final 2.5 seconds so the player feels urgency
        if self.lifetime < 2.5 && ((self.lifetime * 10.0) as i32 % 2 == 0) {
            return;
        }

        // Subtle pulsing ring using sin(age)
        let pulse = 1.0 + 0.12 * (self.age * 6.0).sin();
        let color = self.kind.color();
        draw_circle_lines(self.pos.x, self.pos.y, PICKUP_RADIUS * pulse, 2.0, color);
        draw_text(
            self.kind.label(),
            self.pos.x - 5.0,
            self.pos.y + 6.0,
            20.0,
            color,
        );
    }
}

impl Collidable for Pickup {
    fn position(&self) -> Vec2 {
        self.pos
    }

    fn collider(&self) -> Collider {
        self.collider
    }
}
