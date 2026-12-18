use crate::{
    FIXED_DT,
    audio::SoundBank,
    body::MovingBody,
    collision::{Collidable, Collider},
    projectile::Projectile,
};
use macroquad::prelude::*;

const ROTATION_SPEED: f32 = 5.5; // radians per second
const THRUST_ACCEL: f32 = 420.0; // pixels per second^2
const DRAG_PER_SEC: f32 = 0.485; // velocity multiplier per tick (works at any framerate)
const FIRE_INTERVAL: f32 = 0.15;
const DASH_SPEED: f32 = 750.0;
const DASH_DURATION: f32 = 0.18; // seconds of burst + i-frames
pub const DASH_COOLDOWN: f32 = 1.5; // seconds before next dash
const RESPAWN_INVULN: f32 = 2.0; // seconds of post-hit protection

// Base Medium ship geometry (local space, pointing along +X)
const BASE_HULL: [Vec2; 3] = [
    vec2(16.0, 0.0),    // nose
    vec2(-12.0, -10.0), // rear_left
    vec2(-12.0, 10.0),  // rear_right
];
const BASE_FLAME: [Vec2; 3] = [vec2(-22.0, 0.0), vec2(-12.0, -5.0), vec2(-12.0, 5.0)];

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
        let hull_verts = BASE_HULL.map(|v| v * s);
        let flame_verts = BASE_FLAME.map(|v| v * s);
        let hull_radius = 16.0 * s;
        let visual_radius = 24.0 * s;
        let collision_radius = hull_radius * 0.7; // ~70% of visual size for generous grazing
        let ship_max_speed = max_velocity.or(Some(screen_width() / 2.5));

        // Debug anti-tunneling guard: ship cannot move more than its own radius per tick
        debug_assert!(
            ship_max_speed.unwrap() * FIXED_DT < collision_radius,
            "SHIP_MAX_SPEED is too high for FIXED_DT and risks tunneling!"
        );

        Self {
            body: MovingBody::new(start_pos, ship_max_speed),
            hull_radius,
            visual_radius,
            hull_verts,
            flame_verts,
            thrusting: false,
            fire_cooldown: 0.0,
            collider: Collider::Circle {
                radius: (collision_radius),
            },
            dash_cooldown: 0.0,
            dash_timer: 0.0,
            invuln_timer: RESPAWN_INVULN,
            afterimages: Vec::with_capacity(5),
        }
    }

    pub fn update(&mut self, dt: f32) {
        let was_dashing = self.dash_timer > 0.0;
        // Tick down all gameplay timers first
        tick_down(&mut self.fire_cooldown, dt);
        tick_down(&mut self.dash_cooldown, dt);
        tick_down(&mut self.invuln_timer, dt);
        tick_down(&mut self.dash_timer, dt);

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

        // Update ship rotation
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            self.body.angle -= ROTATION_SPEED * dt;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.body.angle += ROTATION_SPEED * dt;
        }

        // 2. Update velocity along the currently-faced vector (not along a stale heading's vector)
        self.thrusting = is_key_down(KeyCode::Up) || is_key_down(KeyCode::W);
        if self.thrusting {
            self.body
                .apply_acceleration(self.body.forward_vector() * THRUST_ACCEL, dt);
        } else if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            self.body
                .apply_acceleration(-self.body.forward_vector() * THRUST_ACCEL, dt);
        }

        // 3. Apply drag & clamp max speed
        // 0.988^60fps ≈ 0.485 (retains ~48.5% of speed per second of coasting)
        self.body.apply_drag(DRAG_PER_SEC, dt);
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

        let rot = Vec2::from_angle(self.body.angle);

        self.body.for_each_wrapped_pos(self.visual_radius, |pos| {
            // Ship triangle defined in local space (pointing along +X)
            if self.is_dashing() {
                draw_circle_lines(pos.x, pos.y, self.hull_radius * 2.2, 1.5, SKYBLUE);
                draw_local_triangle(pos, rot, self.hull_verts, 1.0, 2.0, SKYBLUE);
            } else {
                draw_local_triangle(pos, rot, self.hull_verts, 1.0, 2.0, WHITE);
            }

            // Simple thruster flame indicator while thrusting
            if self.thrusting {
                draw_local_triangle(pos, rot, self.flame_verts, 1.0, 1.5, ORANGE);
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
        self.fire_cooldown = FIRE_INTERVAL;
        let nose = self.body.position + self.body.forward_vector() * self.hull_radius;
        sounds.play(&sounds.shoot, 0.4);
        Some(Projectile::new(
            nose,
            self.body.angle,
            Some(self.body.velocity),
            None,
        ))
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
                radius: self.hull_radius * 2.2,
            }
        } else {
            self.collider
        }
    }
}

fn tick_down(timer: &mut f32, dt: f32) {
    *timer = (*timer - dt).max(0.0);
}

fn draw_local_triangle(
    pos: Vec2,
    rot: Vec2,
    verts: [Vec2; 3],
    scale: f32,
    thickness: f32,
    color: Color,
) {
    let a = pos + rot.rotate(verts[0] * scale);
    let b = pos + rot.rotate(verts[1] * scale);
    let c = pos + rot.rotate(verts[2] * scale);
    draw_triangle_lines(a, b, c, thickness, color);
}
