mod asteroid;
mod audio;
mod body;
mod collision;
mod effects;
mod projectile;
mod render;
mod ship;
mod ui;
mod world;

use crate::{audio::SoundBank, render::render_loop, world::World};
use macroquad::prelude::*;

pub const FIXED_FPS: f32 = 60.0;
pub const FIXED_DT: f32 = 1.0 / FIXED_FPS;

fn window_conf() -> Conf {
    Conf {
        window_title: "Asteroids - Phase 1".to_owned(),
        window_width: 960,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut accumulator: f32 = 0.0;
    let mut debug_mode = false;
    let mut throttle_fps = false;
    let mut world = World::new();
    let sounds = SoundBank::load().await;

    loop {
        // Handle one-shot toggles per render frame so they aren't missed
        if is_key_pressed(KeyCode::F1) {
            debug_mode = !debug_mode;
        }
        if is_key_pressed(KeyCode::F2) {
            throttle_fps = !throttle_fps;
        }
        if is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift) {
            world.queue_dash();
        }

        accumulator += get_frame_time().min(0.1);

        while accumulator >= FIXED_DT {
            world.update(FIXED_DT, &sounds);
            accumulator -= FIXED_DT;
        }

        // Render
        render_loop(&world, debug_mode);

        if throttle_fps {
            draw_text("THROTTLED (~20 FPS) [F2]", 16.0, 52.0, 20.0, YELLOW);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        next_frame().await;
    }
}
