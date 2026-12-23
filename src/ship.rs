use crate::{
    FIXED_DT,
    audio::SoundBank,
    body::MovingBody,
    collision::{Collidable, Collider},
    helpers::{draw_local_triangle, tick_down},
    input::InputState,
    pickup::PickupKind,
    projectile::{BULLET_RADIUS, Projectile},
};
use bon::{Builder, bon, builder};
use macroquad::prelude::*;

const ROTATION_SPEED: f32 = 5.5; // radians per second
const THRUST_ACCEL: f32 = 420.0; // pixels per second^2
const DRAG_PER_SEC: f32 = 0.15; // velocity multiplier per tick (works at any framerate)
const OVERDRIVE_THRUST_ACCEL: f32 = THRUST_ACCEL * 2.0;
const OVERDRIVE_DRAG_PER_SEC: f32 = 0.02;
const OVERDRIVE_BOOST: f32 = 2.0;
const FIRE_INTERVAL: f32 = 0.15;
const DASH_SPEED: f32 = 1000.0;
const DASH_DURATION: f32 = 0.18; // seconds of burst + i-frames
pub const DASH_COOLDOWN: f32 = 1.5; // seconds before next dash
const RESPAWN_INVULN: f32 = 2.0; // seconds of post-hit protection
const SHIELD_REGEN_RATE: f32 = 0.25; // 4 seconds to recharge from 0 to 1
pub const SHIELD_COLOR: Color = Color::new(0.3, 0.8, 1.0, 0.55);
const DASH_AURA_MULTIPLIER: f32 = 4.0;

// Base Medium ship geometry (local space, pointing along +X)
const BASE_HULL: [Vec2; 3] = [
    vec2(16.0, 0.0),    // nose
    vec2(-12.0, -10.0), // rear_left
    vec2(-12.0, 10.0),  // rear_right
];
const BASE_FLAME: [Vec2; 3] = [vec2(-22.0, 0.0), vec2(-12.0, -5.0), vec2(-12.0, 5.0)];

#[derive(Debug, Clone, Builder)]
pub struct Ship {
    pub body: MovingBody,
    /// Ship appearance and drawing boundaries, not collisions.
    pub visual_radius: f32,
    pub hull_radius: f32,
    pub hull_verts: [Vec2; 3],
    pub flame_verts: [Vec2; 3],
    pub collider: Collider,
    pub thrusting: bool,
    pub fire_cooldown: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub invuln_timer: f32,
    pub afterimages: Vec<(Vec2, f32)>,
    pub buffs: ActiveBuffs,
    pub shield: f32,             // 0.0 (broken) to 1.0 (full & active)
    pub shield_regen_rate: f32,  // Shield percent regen per second
    pub shield_regen_delay: f32, // seconds remaining before recharge begins
}

pub enum ShipSize {
    Small,
    Medium,
    Large,
}

impl ShipSize {
    /// Scale factor relative to a standard Medium ship
    pub fn scale(self) -> f32 {
        match self {
            ShipSize::Small => 0.75,
            ShipSize::Medium => 1.0,
            ShipSize::Large => 1.35,
        }
    }
}

impl Ship {
    pub fn new(start_pos: Vec2, size: ShipSize, max_velocity: Option<f32>) -> Self {
        let s = size.scale();
        let hull_radius = 16.0 * s;
        let collision_radius = hull_radius * 0.7; // ~70% of visual size for generous grazing
        let max_velocity = max_velocity.unwrap_or(screen_width() / 2.5);

        // Debug anti-tunneling guard: ship cannot move more than its own radius per tick
        debug_assert!(
            max_velocity * FIXED_DT < collision_radius,
            "SHIP_MAX_SPEED is too high for FIXED_DT and risks tunneling!"
        );

        let body = MovingBody::builder()
            .position(start_pos)
            .max_velocity(max_velocity)
            .build();

        Self::builder()
            .body(body)
            .hull_radius(hull_radius)
            .visual_radius(24.0 * s)
            .hull_verts(BASE_HULL.map(|v| v * s))
            .flame_verts(BASE_FLAME.map(|v| v * s))
            .thrusting(false)
            .fire_cooldown(0.0)
            .collider(Collider::Circle {
                radius: collision_radius,
            })
            .dash_cooldown(0.0)
            .dash_timer(0.0)
            .invuln_timer(RESPAWN_INVULN)
            .afterimages(Vec::with_capacity(5))
            .buffs(ActiveBuffs::new())
            .shield(1.0)
            .shield_regen_rate(SHIELD_REGEN_RATE)
            .shield_regen_delay(0.0)
            .build()
    }

    pub fn update(&mut self, dt: f32, input: InputState) {
        let was_dashing = self.dash_timer > 0.0;
        // Tick down all gameplay timers first
        tick_down(&mut self.fire_cooldown, dt);
        tick_down(&mut self.dash_cooldown, dt);
        tick_down(&mut self.invuln_timer, dt);
        tick_down(&mut self.dash_timer, dt);

        // Update shields
        if self.shield < 1.0 {
            if self.shield_regen_delay > 0.0 {
                tick_down(&mut self.shield_regen_delay, dt);
            } else {
                self.shield = (self.shield + self.shield_regen_rate * dt).min(1.0);
            }
        }

        self.buffs.update(dt);

        if was_dashing {
            self.thrusting = false;

            // When dash ends, bleed speed back to normal max so exit feels controlled
            if self.dash_timer <= 0.0 {
                // Exact tick the dash ended
                self.body.clamp_max_velocity();
                self.afterimages.clear();
            } else {
                // Still mid-dash
                self.thrusting = false;
                self.record_afterimage();
                // Move at full dash speed without drag or normal max_velocity cap
                self.body.integrate_position(dt);
                self.body.clamp_wrapped_position_to_screen();
                return;
            }
        }

        // Ship rotation (-1.0 = left, 0.0 = none, +1.0 = right)
        self.body.angle += input.turn * self.rotation_speed() * dt;

        // Thrust. Update velocity along the currently-faced vector
        self.thrusting = input.thrust > 0.0;

        if input.thrust != 0.0 {
            let boost = if self.buffs.overdrive > 0.0 {
                OVERDRIVE_BOOST
            } else {
                1.0
            };
            let accel = self.body.forward_vector() * (input.thrust * self.thrust_accel() * boost);
            self.body.apply_acceleration(accel, dt);
        }

        // Drag & clamped max-speed
        // 0.988^60fps ≈ 0.485 (retains ~48.5% of speed per second of coasting)
        self.body.apply_drag(self.drag_per_sec(), dt);
        self.body.clamp_max_velocity();

        // 4. Integrate position & wrap around screen edges
        self.body.integrate_position(dt);
        self.body.clamp_wrapped_position_to_screen();
    }

    pub fn draw(&self, debug: bool) {
        // Blink the ship at ~10Hz so the player clearly sees when protection is about to end:
        let blink_hidden = self.invuln_timer > 0.0 && ((self.invuln_timer * 10.0) as i32 % 2 == 0);
        if blink_hidden {
            return;
        }
        let hull_color = if self.is_dashing() {
            SKYBLUE
        } else if self.buffs.overdrive > 0.0 {
            LIME
        } else {
            WHITE
        };
        let flame_color = if self.buffs.overdrive > 0.0 {
            LIME
        } else {
            ORANGE
        };

        let rot = Vec2::from_angle(self.body.angle);

        self.body.for_each_wrapped_pos(self.visual_radius, |pos| {
            // Ship triangle defined in local space (pointing along +X)
            self.draw_hull(pos, rot, hull_color);

            if self.is_dashing() {
                draw_circle_lines(
                    pos.x,
                    pos.y,
                    self.hull_radius * DASH_AURA_MULTIPLIER,
                    1.5,
                    SKYBLUE,
                );
            }

            // Simple thruster flame indicator while thrusting
            if self.thrusting {
                self.draw_flame(pos, rot, flame_color)
            }

            // Shield lines
            if self.shield >= 1.0 {
                // Semi-transparent cyan lines
                draw_circle_lines(pos.x, pos.y, self.hull_radius * 1.25, 1.5, SHIELD_COLOR);
            }

            // Debug overlay: hurtbox circle + velocity vector
            if debug {
                self.collider.draw_debug(pos, GREEN);
                let vel_end = pos + self.body.velocity * 0.25;
                draw_line(pos.x, pos.y, vel_end.x, vel_end.y, 1.5, YELLOW);
            }
        });

        // Shrinking, fading afterimages (oldest = index 0 = smallest & faintest)
        let count = self.afterimages.len().max(1) as f32;
        self.afterimages
            .iter()
            .enumerate()
            .for_each(|(i, &(ghost_pos, ghost_angle))| {
                let t = (i as f32 + 1.0) / count; // 0.2 ..= 1.0
                let ghost_scale = 0.5 + 0.45 * t; // shrinks from 95% down to 50%
                let color = Color::new(0.0, 1.0, 1.0, 0.15 + 0.45 * t);
                draw_local_triangle(
                    ghost_pos,
                    Vec2::from_angle(ghost_angle),
                    self.hull_verts,
                    ghost_scale,
                    1.0,
                    color,
                );
            });
    }
    fn draw_hull(&self, pos: Vec2, rot: Vec2, color: Color) {
        draw_local_triangle(pos, rot, self.hull_verts, 1.0, 2.0, color);
    }
    fn draw_flame(&self, pos: Vec2, rot: Vec2, color: Color) {
        draw_local_triangle(pos, rot, self.flame_verts, 1.0, 1.5, color);
    }

    pub fn record_afterimage(&mut self) {
        // Record afterimage trail (cap at 5 ghosts)
        self.afterimages.push((self.body.position, self.body.angle));
        if self.afterimages.len() > 5 {
            self.afterimages.remove(0);
        }
    }

    pub fn try_fire(&mut self, sounds: &SoundBank) -> Option<Projectile> {
        if self.fire_cooldown > 0.0 {
            return None;
        }
        self.fire_cooldown = self.fire_interval();
        let nose = self.body.position + self.body.forward_vector() * self.hull_radius;
        let (color, explosive) = if self.buffs.explosive_shot > 0.0 {
            (RED, true)
        } else if self.buffs.heavy_cannon > 0.0 {
            (MAGENTA, false)
        } else {
            (YELLOW, false)
        };
        let (hits_left, radius) = if self.buffs.heavy_cannon > 0.0 {
            (3, BULLET_RADIUS * 3.0)
        } else {
            (1, BULLET_RADIUS)
        };
        sounds.play(&sounds.shoot, 0.4);
        Some(
            Projectile::builder()
                .spawn_position(nose)
                .angle(self.body.angle)
                .radius(radius)
                .added_velocity(self.body.velocity)
                .color(color)
                .hits_left(hits_left)
                .explosive(explosive)
                .build(),
        )
    }
    fn fire_interval(&self) -> f32 {
        if self.buffs.rapid_fire > 0.0 {
            FIRE_INTERVAL * 0.45
        } else {
            FIRE_INTERVAL
        }
    }
    fn thrust_accel(&self) -> f32 {
        if self.buffs.overdrive > 0.0 {
            OVERDRIVE_THRUST_ACCEL
        } else {
            THRUST_ACCEL
        }
    }
    fn rotation_speed(&self) -> f32 {
        if self.buffs.overdrive > 0.0 {
            ROTATION_SPEED * 1.35
        } else {
            ROTATION_SPEED
        }
    }
    fn drag_per_sec(&self) -> f32 {
        if self.buffs.overdrive > 0.0 {
            OVERDRIVE_DRAG_PER_SEC
        } else {
            DRAG_PER_SEC
        }
    }

    pub fn is_dashing(&self) -> bool {
        self.dash_timer > 0.0
    }

    pub fn is_invulnerable(&self) -> bool {
        self.is_dashing() || self.invuln_timer > 0.0
    }

    pub fn thruster_position(&self) -> Vec2 {
        self.body.position + self.body.forward_vector().rotate(self.flame_verts[0])
    }

    /// Attempts to start a dash along the ship's current facing vector.
    /// Returns true if the dash actually fired (so we can consume the input buffer).
    pub fn try_dash(&mut self, sounds: &SoundBank) -> bool {
        if self.dash_cooldown > 0.0 || self.is_dashing() {
            return false;
        }
        self.dash_timer = DASH_DURATION;
        self.dash_cooldown = DASH_COOLDOWN;
        self.body.velocity = self.body.forward_vector() * DASH_SPEED;
        self.afterimages.clear();
        sounds.play(&sounds.dash, 0.6);
        true
    }

    /// Resets ship to center (or keeps position with knockback) and grants i-frames.
    pub fn on_hit(&mut self) {
        self.body.position = vec2(screen_width() * 0.5, screen_height() * 0.5);
        self.body.velocity = Vec2::ZERO;
        self.dash_timer = 0.0;
        self.invuln_timer = RESPAWN_INVULN;
        self.shield = 1.0;
        self.shield_regen_delay = 0.0;
        self.buffs.clear();
        self.afterimages.clear();
    }
}

impl Collidable for Ship {
    fn position(&self) -> Vec2 {
        self.body.position
    }

    fn collider(&self) -> Collider {
        if self.is_dashing() {
            Collider::Circle {
                radius: self.hull_radius * DASH_AURA_MULTIPLIER,
            }
        } else {
            self.collider
        }
    }
}

pub const RAPID_FIRE_DURATION: f32 = 8.0;
pub const OVERDRIVE_DURATION: f32 = 9.0;
pub const EXPLOSIVE_SHOT_DURATION: f32 = 7.0;
pub const HEAVY_CANNON_DURATION: f32 = 7.0;

#[derive(Default, Copy, Clone, Debug)]
pub struct ActiveBuffs {
    pub rapid_fire: f32,
    pub overdrive: f32,
    pub explosive_shot: f32,
    pub heavy_cannon: f32,
}

impl ActiveBuffs {
    pub fn new() -> Self {
        Self {
            rapid_fire: 0.0,
            overdrive: 0.0,
            explosive_shot: 0.0,
            heavy_cannon: 0.0,
        }
    }
    pub fn update(&mut self, dt: f32) {
        tick_down(&mut self.rapid_fire, dt);
        tick_down(&mut self.overdrive, dt);
        tick_down(&mut self.explosive_shot, dt);
        tick_down(&mut self.heavy_cannon, dt);
    }

    pub fn apply(&mut self, kind: PickupKind, wave: u32) {
        let modifier = wave.saturating_div(10) as f32 * 1.2;
        match kind {
            PickupKind::RapidFire => self.rapid_fire = RAPID_FIRE_DURATION * modifier,
            PickupKind::Overdrive => self.overdrive = OVERDRIVE_DURATION * modifier,
            PickupKind::ExplosiveShot => self.explosive_shot = EXPLOSIVE_SHOT_DURATION * modifier,
            PickupKind::HeavyCannon => self.heavy_cannon = HEAVY_CANNON_DURATION * modifier,
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
