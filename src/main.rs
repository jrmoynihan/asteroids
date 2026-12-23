mod asteroid;
mod audio;
mod body;
mod bot;
mod collision;
mod effects;
mod helpers;
mod input;
mod pickup;
mod projectile;
mod render;
mod ship;
mod state;
mod stats;
mod ui;
mod world;

use crate::{
    input::InputState,
    render::render_loop,
    state::{GameState, GameStatus},
    ui::draw_title_screen,
    world::World,
};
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
    dioxus_devtools::connect_subsecond();
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut state = GameState::new(None).await;

    loop {
        subsecond::call(|| tick(&mut state));

        next_frame().await;
    }
}

fn tick(state: &mut GameState) {
    // Handle one-shot toggles per render frame so they aren't missed
    if is_key_pressed(KeyCode::F1) {
        state.debug_mode = !state.debug_mode;
    }
    if is_key_pressed(KeyCode::F2) {
        state.throttle_fps = !state.throttle_fps;
    }

    match state.status {
        GameStatus::Title => {
            if is_key_pressed(KeyCode::Enter) {
                state.reset_world();
                state.status = GameStatus::Playing
            }
        }
        GameStatus::Playing => {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                state.status = GameStatus::Paused;
                return;
            }
            if is_key_pressed(KeyCode::Tab) {
                state.show_stats = !state.show_stats;
            }
            // Refresh input once per render frame
            state.input = InputState::from_keyboard(&mut state.input);
            if state.input.dash_pressed {
                state.world.queue_dash();
            }

            state.accumulator += get_frame_time().min(0.1);
            while state.accumulator >= FIXED_DT {
                state.world.update(FIXED_DT, state.input, &state.sounds);
                state.accumulator -= FIXED_DT;
            }

            if state.world.lives == 0 {
                state.status = GameStatus::GameOver;
            }

            if state.world.score > state.high_score {
                state.high_score = state.world.score;
                state::save_high_score(state.high_score);
            }
            #[cfg(debug_assertions)]
            if state.debug_mode {
                if is_key_pressed(KeyCode::RightBracket) {
                    let next = state.world.wave + 1;
                    state.world.jump_to_wave(next);
                }
                if is_key_pressed(KeyCode::LeftBracket) {
                    let prev = state.world.wave.saturating_sub(1).max(1);
                    state.world.jump_to_wave(prev);
                }
            }
        }
        GameStatus::Paused => {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                state.status = GameStatus::Playing;
            } else if is_key_pressed(KeyCode::R) {
                state.reset_world();
                state.status = GameStatus::Playing;
            }
        }
        GameStatus::GameOver => {
            if is_key_pressed(KeyCode::Enter) {
                state.reset_world();
                state.status = GameStatus::Playing;
            } else if is_key_pressed(KeyCode::Escape) {
                state.status = GameStatus::Title;
            }
            if state.world.score > state.high_score {
                state.high_score = state.world.score;
                state::save_high_score(state.high_score);
            }
        }
    }

    // Render everything
    render_loop(&state);

    if state.throttle_fps {
        draw_text("THROTTLED (~20 FPS) [F2]", 16.0, 52.0, 20.0, YELLOW);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
