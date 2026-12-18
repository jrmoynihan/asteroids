use macroquad::{
    color::{BLUE, LIGHTGRAY, ORANGE, SKYBLUE},
    input::{KeyCode, is_key_down},
    math::{Vec2, vec2},
    rand::ChooseRandom,
    shapes::draw_circle_lines,
    window::{screen_height, screen_width},
};

use crate::{
    asteroid::{self, Asteroid, AsteroidSize, SAFE_SPAWN_RADIUS},
    audio::SoundBank,
    collision::{Collidable, Collider},
    effects::{CameraShake, Particle, ShockwaveRing},
    projectile::Projectile,
    ship::{Ship, ShipSize},
};

const SHOCKWAVE_RADIUS: f32 = 90.0;

pub struct World {
    /// Player's score
    pub score: u32,
    /// Wave of the game
    pub wave: u32,
    /// # of player lives
    pub lives: u32,
    /// Spawned asteroids
    pub asteroids: Vec<Asteroid>,
    /// Spawned projectiles
    pub bullet_projectiles: Vec<Projectile>,
    /// Spawned shockwave rings
    pub shockwave_rings: Vec<ShockwaveRing>,
    /// Spawned ship
    pub ship: Ship,
    /// Brief breathing room before next wave spawns
    pub wave_delay: f32,
    // Input buffer to pressing to dash
    pub dash_buffer: f32,
    // Non-interactive particle effects
    pub particles: Vec<Particle>,
    // Camera shake on the game area
    pub shake: CameraShake,
    // How long the hit-stop timer is running
    pub hitstop_timer: f32,
}

impl World {
    pub fn new() -> Self {
        let horizontal_center = screen_width() * 0.5;
        let vertical_center = screen_height() * 0.5;
        let ship = Ship::new(
            vec2(horizontal_center, vertical_center),
            ShipSize::Medium,
            None,
        );
        Self {
            lives: 3,
            score: 0,
            wave: 1,
            wave_delay: 0.0,
            asteroids: asteroid::spawn_wave(1, ship.body.position),
            bullet_projectiles: Vec::with_capacity(20),
            shockwave_rings: Vec::new(),
            ship,
            dash_buffer: 0.0,
            particles: Vec::with_capacity(10),
            shake: CameraShake::new(),
            hitstop_timer: 0.0,
        }
    }

    pub fn draw(&self, debug_mode: bool) {
        for a in self.asteroids.iter() {
            a.draw(debug_mode);
        }
        for p in self.bullet_projectiles.iter() {
            p.draw();
        }
        for r in self.shockwave_rings.iter() {
            r.draw();
        }
        for p in self.particles.iter() {
            p.draw();
        }
        self.ship.draw(debug_mode);

        // Make sure no asteroids spawn within this safe respawn radius
        if debug_mode {
            let safe_radius_color = BLUE.with_alpha(0.3);
            draw_circle_lines(
                self.ship.body.position.x,
                self.ship.body.position.y,
                SAFE_SPAWN_RADIUS,
                1.0,
                safe_radius_color,
            );
        }
    }

    pub fn update(&mut self, dt: f32, sounds: &SoundBank) {
        // Camera shake always decays in real time, even during hit-stop!
        self.shake.update(dt);

        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt).max(0.0);
            return; // Freeze simulation for impact weight
        }

        let mut pending_asteroids: Vec<Asteroid> = Vec::new();
        let mut shockwave_origins: Vec<Vec2> = Vec::new();

        self.update_entities(dt, sounds);
        self.resolve_projectile_hits(&mut pending_asteroids, sounds);
        self.resolve_ship_hits(&mut shockwave_origins, sounds);
        self.resolve_shockwaves(&mut shockwave_origins, &mut pending_asteroids);
        self.cleanup_and_advance_wave(pending_asteroids, dt);
    }

    fn update_entities(&mut self, dt: f32, sounds: &SoundBank) {
        if self.dash_buffer > 0.0 {
            self.dash_buffer = (self.dash_buffer - dt).max(0.0);
            if self.ship.try_dash(sounds) {
                self.dash_buffer = 0.0;
            }
        }

        self.ship.update(dt);

        if self.ship.thrusting {
            let rear_angle = self.ship.body.angle + std::f32::consts::PI;
            Particle::spawn_burst(
                &mut self.particles,
                self.ship.thruster_position(),
                4,
                (200.0, 300.0),
                ORANGE,
                Some((rear_angle - 0.35, rear_angle + 0.35)),
                None,
                None,
            );
        }

        if is_key_down(KeyCode::Space) {
            if let Some(p) = self.ship.try_fire(sounds) {
                self.bullet_projectiles.push(p);
            }
        }
        for p in self.bullet_projectiles.iter_mut() {
            p.update(dt);
        }
        for a in self.asteroids.iter_mut() {
            a.update(dt);
        }
        for r in self.shockwave_rings.iter_mut() {
            r.update(dt);
        }
        for p in self.particles.iter_mut() {
            p.update(dt);
        }
    }

    fn resolve_projectile_hits(
        &mut self,
        pending_asteroids: &mut Vec<Asteroid>,
        sounds: &SoundBank,
    ) {
        for p in self.bullet_projectiles.iter_mut() {
            if !p.alive {
                continue;
            }
            for a in self.asteroids.iter_mut() {
                if !a.alive {
                    continue;
                }
                if p.collides_with(a) {
                    p.alive = false;
                    a.alive = false;
                    self.score += match a.size {
                        AsteroidSize::Large => 20,
                        AsteroidSize::Medium => 50,
                        AsteroidSize::Small => 100,
                    };
                    Particle::spawn_burst(
                        &mut self.particles,
                        a.body.position,
                        10,
                        (60.0, 220.0),
                        LIGHTGRAY,
                        None,
                        None,
                        None,
                    );
                    sounds.play(&sounds.explode, 0.5);
                    pending_asteroids.extend(a.split(p.body.velocity));
                    self.shake.add_trauma(0.22);
                    break; // One bullet can only destroy one asteroid
                }
            }
        }
    }

    // fn bullet_destroys_asteroid(&self, p: &mut Projectile, a: &mut Asteroid) {
    //
    // }

    fn resolve_ship_hits(&mut self, shockwave_origins: &mut Vec<Vec2>, sounds: &SoundBank) {
        for a in self.asteroids.iter_mut() {
            if !a.alive || !self.ship.collides_with(a) {
                continue;
            }

            if self.ship.is_dashing() {
                if a.size == AsteroidSize::Small {
                    // The Action Twist: Phase Dash shatters small asteroids!
                    a.alive = false;
                    self.ship.invuln_timer += 0.2; // Brief invuln
                    self.ship.dash_cooldown = 0.0; // Reset dash
                    self.score += 150; // Bonus points for risky dash-shatter
                    shockwave_origins.push(a.body.position); // Queue the blast wave
                    sounds.play(&sounds.shatter, 0.7);
                    Particle::spawn_burst(
                        &mut self.particles,
                        a.body.position,
                        18,
                        (100.0, 340.0),
                        SKYBLUE,
                        None,
                        None,
                        None,
                    );
                    self.shake.add_trauma(0.42);
                    self.hitstop_timer = self.hitstop_timer.max(0.05);
                }
                // Medium & Large: phase safely right through!
            } else if !self.ship.is_invulnerable() {
                self.lives = self.lives.saturating_sub(1);
                self.ship.on_hit();
                sounds.play(&sounds.hit, 0.85);
                Particle::spawn_burst(
                    &mut self.particles,
                    self.ship.body.forward_vector(),
                    28,
                    (80.0, 320.0),
                    ORANGE,
                    None,
                    None,
                    None,
                );
                self.shake.add_trauma(0.8);
                self.hitstop_timer = 0.09;
                break; // Only take one hit per tick
            }
        }
    }

    fn resolve_shockwaves(
        &mut self,
        shockwave_origins: &mut Vec<Vec2>,
        pending_asteroids: &mut Vec<Asteroid>,
    ) {
        let blast_collider = Collider::Circle {
            radius: SHOCKWAVE_RADIUS,
        };
        while let Some(origin) = shockwave_origins.pop() {
            // Queue the shockwave *effect* ring
            self.shockwave_rings.push(ShockwaveRing {
                position: origin,
                timer: 0.0,
                duration: 0.25,
                max_radius: SHOCKWAVE_RADIUS,
            });

            for a in self.asteroids.iter_mut() {
                if !a.alive {
                    continue;
                }
                if !blast_collider.intersects(origin, a.collider(), a.position()) {
                    continue;
                }

                match a.size {
                    AsteroidSize::Small => {
                        a.alive = false;
                        self.score += 150;
                        // Chain reaction: a blasted Small triggers its own shockwave!
                        shockwave_origins.push(a.body.position);
                    }
                    AsteroidSize::Medium => {
                        a.alive = false;
                        self.score += 50;
                        // Push fragments outward away from the blast center
                        let blast_dir = a.body.position - origin;
                        pending_asteroids.extend(a.split(blast_dir));
                    }
                    AsteroidSize::Large => {
                        // Large rocks are too heavy to crack from a shockwave (or split them too if you prefer)
                    }
                }
            }
        }
    }
    fn cleanup_and_advance_wave(&mut self, pending_asteroids: Vec<Asteroid>, dt: f32) {
        // Cleanup dead entities & commit new fragments
        self.bullet_projectiles.retain(|p| p.alive);
        self.asteroids.retain(|a| a.alive);
        self.asteroids.extend(pending_asteroids);
        self.shockwave_rings.retain(|r| r.timer < r.duration);
        self.particles.retain(|p| p.is_alive());

        // Check if we need a new wave
        if self.asteroids.is_empty() {
            if self.wave_delay <= 0.0 {
                self.wave_delay = 1.5; // 1.5s breather
            } else {
                self.wave_delay -= dt;
                if self.wave_delay <= 0.0 {
                    self.wave += 1;
                    self.asteroids = asteroid::spawn_wave(self.wave, self.ship.body.position);
                }
            }
        }
    }
    pub fn queue_dash(&mut self) {
        self.dash_buffer = 0.12; // 120ms input buffer
    }
}
