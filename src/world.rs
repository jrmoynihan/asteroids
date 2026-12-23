use macroquad::{
    color::{BLUE, LIGHTGRAY, LIME, ORANGE, SKYBLUE},
    input::{KeyCode, is_key_down},
    math::{Vec2, vec2},
    rand::gen_range,
    shapes::draw_circle_lines,
    window::{screen_height, screen_width},
};

use crate::{
    asteroid::{self, Asteroid, AsteroidSize, SAFE_SPAWN_RADIUS},
    audio::SoundBank,
    collision::{Collidable, Collider},
    effects::{CameraShake, Particle, ShockwaveRing},
    input::InputState,
    pickup::{Pickup, PickupKind},
    projectile::Projectile,
    ship::{SHIELD_COLOR, Ship, ShipSize},
    stats::{KillSource, RunStats},
};

const SHOCKWAVE_RADIUS: f32 = 90.0;
const EXTRA_LIFE_STEP: u32 = 10_000;
const COMBO_WINDOW: f32 = 2.5;

pub struct World {
    // Seed for the world generation
    pub seed: u64,
    // Seconds elapsed to complete the wave
    pub wave_timer: f32,
    // Seconds elapsed in all waves
    pub total_time: f32,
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
    // Non-interactive star particles
    pub stars: Vec<Particle>,
    /// Buff objects the ship can pickup by firing at
    pub pickups: Vec<Pickup>,
    /// Score left until an extra life is given to the player
    pub score_until_next_extra_life: u32,
    /// Statistics for the run
    pub run_stats: RunStats,
    /// Kill streak combo counter
    pub combo_count: u32,
    /// Kill streak combo timer
    pub combo_timer: f32,
}

impl World {
    pub fn new(seed: Option<u64>) -> Self {
        let horizontal_center = screen_width() * 0.5;
        let vertical_center = screen_height() * 0.5;
        let ship = Ship::new(
            vec2(horizontal_center, vertical_center),
            ShipSize::Medium,
            None,
        );
        let mut stars = Vec::new();
        for _ in 0..50 {
            stars.push(
                Particle::spawn_with_variance()
                    .speed_range((0.1, 5.0))
                    .lifetime_range((3000.0, 9000.0))
                    .size_range((0.9, 1.2))
                    .drag(1.0)
                    .call(),
            )
        }
        Self {
            seed: seed.unwrap_or_else(|| macroquad::miniquad::date::now() as u64),
            wave_timer: 0.0,
            total_time: 0.0,
            lives: 3,
            score: 0,
            wave: 1,
            wave_delay: 0.0,
            asteroids: asteroid::spawn_wave(1, ship.body.position, seed),
            bullet_projectiles: Vec::with_capacity(20),
            shockwave_rings: Vec::new(),
            ship,
            dash_buffer: 0.0,
            particles: Vec::with_capacity(10),
            shake: CameraShake::new(),
            hitstop_timer: 0.0,
            stars,
            pickups: Vec::with_capacity(2),
            score_until_next_extra_life: EXTRA_LIFE_STEP,
            run_stats: RunStats::new(),
            combo_count: 0,
            combo_timer: 0.0,
        }
    }

    pub fn draw(&self, debug_mode: bool) {
        for s in self.stars.iter() {
            s.draw();
        }
        for a in self.asteroids.iter() {
            a.draw(debug_mode);
        }
        for p in self.bullet_projectiles.iter() {
            p.draw();
        }
        for r in self.shockwave_rings.iter() {
            r.draw();
        }
        for p in self.pickups.iter() {
            p.draw();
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

    pub fn update(&mut self, dt: f32, input: InputState, sounds: &SoundBank) {
        // Camera shake always decays in real time, even during hit-stop!
        self.shake.update(dt);

        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt).max(0.0);
            return; // Freeze simulation for impact weight
        }

        let mut pending_asteroids: Vec<Asteroid> = Vec::new();
        let mut shockwave_origins: Vec<(Vec2, KillSource)> = Vec::new();

        if !self.asteroids.is_empty() {
            self.wave_timer += dt; // Increment the wave timer
        }
        self.update_entities(dt, input, sounds);
        self.resolve_projectile_hits(&mut pending_asteroids, sounds, &mut shockwave_origins);
        self.resolve_ship_hits(&mut shockwave_origins, sounds);
        self.resolve_shockwaves(&mut shockwave_origins, &mut pending_asteroids);
        self.cleanup_and_advance_wave(pending_asteroids, dt);
    }

    fn update_entities(&mut self, dt: f32, input: InputState, sounds: &SoundBank) {
        if self.dash_buffer > 0.0 {
            self.dash_buffer = (self.dash_buffer - dt).max(0.0);
            if self.ship.try_dash(sounds) {
                self.dash_buffer = 0.0;
            }
        }
        // Kill-streak combos
        if self.combo_timer > 0.0 {
            self.combo_timer = (self.combo_timer - dt).max(0.0);
            if self.combo_timer == 0.0 {
                self.combo_count = 0;
            }
        }

        self.ship.update(dt, input);

        if self.ship.thrusting {
            let rear_angle = self.ship.body.angle + std::f32::consts::PI;
            let particle_color = if self.ship.buffs.overdrive == 0.0 {
                ORANGE
            } else {
                LIME
            };
            Particle::spawn_burst()
                .particles(&mut self.particles)
                .origin(self.ship.thruster_position())
                .count(4)
                .speed_range((200.0, 300.0))
                .color(particle_color)
                .angle_range((rear_angle - 0.35, rear_angle + 0.35))
                .call();
        }

        if input.fire {
            if let Some(p) = self.ship.try_fire(sounds) {
                self.bullet_projectiles.push(p);
            }
        }
        for s in self.stars.iter_mut() {
            s.update(dt);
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
        for p in self.pickups.iter_mut() {
            p.update(dt);
        }
    }

    fn resolve_projectile_hits(
        &mut self,
        pending_asteroids: &mut Vec<Asteroid>,
        sounds: &SoundBank,
        shockwave_origins: &mut Vec<(Vec2, KillSource)>,
    ) {
        let mut kill_points: Vec<u32> = Vec::new();

        for p in self.bullet_projectiles.iter_mut() {
            if p.lifetime <= 0.0 || p.hits_left == 0 {
                continue;
            }
            for a in self.asteroids.iter_mut() {
                if !a.alive {
                    continue;
                }
                if p.collides_with(a) {
                    p.hits_left -= 1;
                    a.alive = false;

                    if p.explosive {
                        shockwave_origins.push((a.body.position, KillSource::ExplosiveShot));
                        self.run_stats
                            .record_kill(KillSource::ExplosiveShot, a.size);
                    } else {
                        self.run_stats.record_kill(KillSource::Fire, a.size);
                    }
                    kill_points.push(match a.size {
                        AsteroidSize::Large => 20,
                        AsteroidSize::Medium => 50,
                        AsteroidSize::Small => 100,
                    });

                    // Spawn a pickup buff when killing larger asteroids (20% chance)
                    if (a.size == AsteroidSize::Large || a.size == AsteroidSize::Medium)
                        && gen_range(0.0, 1.0) < 0.20
                    {
                        self.pickups
                            .push(Pickup::new(a.body.position, PickupKind::random()));
                    }

                    Particle::spawn_burst()
                        .particles(&mut self.particles)
                        .origin(a.body.position)
                        .count(10)
                        .speed_range((60.0, 220.0))
                        .color(LIGHTGRAY)
                        .call();
                    sounds.play(&sounds.explode, 0.5);
                    pending_asteroids.extend(a.split(p.body.velocity));
                    self.shake.add_trauma(0.22);
                    if p.hits_left == 0 {
                        break;
                    } // Bullet has no more ability to pierce/destroy objects.
                }
            }
        }
        kill_points.iter().for_each(|&p| self.register_kill(p));
    }

    // fn bullet_destroys_asteroid(&self, p: &mut Projectile, a: &mut Asteroid) {
    //
    // }

    fn resolve_ship_hits(
        &mut self,
        shockwave_origins: &mut Vec<(Vec2, KillSource)>,
        sounds: &SoundBank,
    ) {
        let mut kill_points: Vec<u32> = Vec::new();

        for p in self.pickups.iter_mut() {
            if p.lifetime > 0.0 && self.ship.collides_with(p) {
                p.lifetime = 0.0;
                self.ship.buffs.apply(p.kind, self.wave);
                Particle::spawn_burst()
                    .origin(self.ship.position())
                    .particles(&mut self.particles)
                    .color(p.kind.color())
                    .count(5)
                    .call();
                sounds.play(&sounds.dash, 0.7);
            }
        }

        for a in self.asteroids.iter_mut() {
            if !a.alive || !self.ship.collides_with(a) {
                continue;
            }

            if self.ship.is_dashing() {
                if a.size == AsteroidSize::Small {
                    // The Action Twist: Phase Dash shatters small asteroids!
                    a.alive = false;
                    self.run_stats
                        .record_kill(KillSource::DashExplosion, a.size);
                    self.ship.invuln_timer += 0.2; // Brief invuln
                    self.ship.dash_cooldown = 0.0; // Reset dash
                    kill_points.push(150); // Bonus points for risky dash-shatter
                    shockwave_origins.push((a.body.position, KillSource::DashExplosion)); // Queue the blast wave
                    sounds.play(&sounds.shatter, 0.7);
                    Particle::spawn_burst()
                        .particles(&mut self.particles)
                        .origin(a.body.position)
                        .count(18)
                        .speed_range((100.0, 340.0))
                        .color(SKYBLUE)
                        .call();
                    self.shake.add_trauma(0.42);
                    self.hitstop_timer = self.hitstop_timer.max(0.05);
                }
                // Medium & Large: phase safely right through!
            } else if !self.ship.is_invulnerable() {
                if self.ship.shield >= 1.0 {
                    // Shield absorbs the blow! No life lost, no center teleport.
                    self.ship.shield = 0.0;
                    self.ship.shield_regen_delay = 5.0;
                    self.ship.invuln_timer = 0.8; // Brief grace period to escape the rock
                    sounds.play(&sounds.shatter, 0.8);
                    self.shake.add_trauma(0.5);
                    self.hitstop_timer = 0.06;
                    // Spawn a cyan burst
                    Particle::spawn_burst()
                        .particles(&mut self.particles)
                        .origin(self.ship.body.position)
                        .count(3)
                        .color(SHIELD_COLOR)
                        .call();
                } else {
                    // Shield was down — lose a life as before (and reset shield to 1.0 on respawn)
                    let hit_pos = self.ship.body.position;
                    self.lives = self.lives.saturating_sub(1);
                    self.ship.on_hit(); // Also clears buffs & restores shield = 1.0
                    self.ship.dash_cooldown = 0.0;
                    self.combo_count = 0;
                    self.combo_timer = 0.0;
                    sounds.play(&sounds.hit, 0.85);
                    Particle::spawn_burst()
                        .particles(&mut self.particles)
                        .origin(hit_pos)
                        .count(28)
                        .speed_range((80.0, 320.0))
                        .color(ORANGE)
                        .call();
                    self.shake.add_trauma(0.8);
                    self.hitstop_timer = 0.09;
                    break; // Only take one hit per tick
                }
            }
        }
        kill_points.iter().for_each(|&p| self.register_kill(p));
    }

    fn resolve_shockwaves(
        &mut self,
        shockwave_origins: &mut Vec<(Vec2, KillSource)>,
        pending_asteroids: &mut Vec<Asteroid>,
    ) {
        let mut kill_points: Vec<u32> = Vec::new();
        let blast_collider = Collider::Circle {
            radius: SHOCKWAVE_RADIUS,
        };
        while let Some((origin, kill_source)) = shockwave_origins.pop() {
            // Queue the shockwave *effect* ring
            self.shockwave_rings.push(
                ShockwaveRing::builder()
                    .position(origin)
                    .max_radius(SHOCKWAVE_RADIUS)
                    .build(),
            );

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
                        self.run_stats.record_kill(kill_source, a.size);
                        kill_points.push(150);
                        // Chain reaction: a blasted Small triggers its own shockwave!
                        shockwave_origins.push((a.body.position, kill_source));
                    }
                    AsteroidSize::Medium => {
                        a.alive = false;
                        self.run_stats.record_kill(kill_source, a.size);
                        kill_points.push(50);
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
        kill_points.iter().for_each(|&p| self.register_kill(p));
    }
    fn cleanup_and_advance_wave(&mut self, pending_asteroids: Vec<Asteroid>, dt: f32) {
        // Cleanup dead entities & commit new fragments
        self.bullet_projectiles
            .retain(|p| p.lifetime > 0.0 && p.hits_left > 0);
        self.asteroids.retain(|a| a.alive);
        self.asteroids.extend(pending_asteroids);
        self.shockwave_rings.retain(|r| r.timer < r.duration);
        self.particles.retain(|p| p.is_alive());
        self.pickups.retain(|p| p.lifetime > 0.0);

        // Check if we need a new wave
        if self.asteroids.is_empty() {
            if self.wave_delay <= 0.0 {
                let par_time = 20.0 + (self.wave as f32 * 1.1);
                if self.wave_timer < par_time {
                    let time_saved = par_time - self.wave_timer;
                    let speed_bonus = (time_saved * 100.0).round() as u32;
                    self.add_score(speed_bonus);
                }

                self.wave_delay = 1.5; // 1.5s breather
                // Update timer stats
                self.total_time += self.wave_timer;
                self.run_stats.wave_times.push(self.wave_timer);
            } else {
                self.wave_delay -= dt;
                if self.wave_delay <= 0.0 {
                    self.wave += 1;
                    self.wave_timer = 0.0;
                    self.asteroids =
                        asteroid::spawn_wave(self.wave, self.ship.body.position, Some(self.seed));
                }
            }
        }
    }
    pub fn queue_dash(&mut self) {
        self.dash_buffer = 0.12; // 120ms input buffer
    }
    fn add_score(&mut self, points: u32) {
        self.score += points;
        while self.score >= self.score_until_next_extra_life {
            self.lives += 1;
            self.score_until_next_extra_life += EXTRA_LIFE_STEP;
            // Optional: play a powerup chime or spawn a green particle burst on the ship!
        }
    }

    pub fn combo_multiplier(&self) -> f32 {
        (1.0 + (self.combo_count as f32 * 0.2)).min(4.0)
    }

    pub fn register_kill(&mut self, base_points: u32) {
        self.combo_count += 1;
        self.combo_timer = COMBO_WINDOW;
        let scaled = (base_points as f32 * self.combo_multiplier()).round() as u32;
        self.add_score(scaled);
    }
    pub fn jump_to_wave(&mut self, target_wave: u32) {
        self.wave = target_wave.max(1);
        self.wave_timer = 0.0;
        self.wave_delay = 0.0;
        self.bullet_projectiles.clear();
        self.shockwave_rings.clear();
        self.pickups.clear();
        self.asteroids = asteroid::spawn_wave(self.wave, self.ship.body.position, Some(self.seed));
    }
}
