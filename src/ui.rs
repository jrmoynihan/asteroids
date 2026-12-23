use std::fmt::format;

use macroquad::{
    color::{Color, GRAY, GREEN, LIGHTGRAY, SKYBLUE, WHITE},
    shapes::{draw_circle, draw_rectangle, draw_rectangle_lines},
    text::{self, Font, draw_multiline_text, draw_text},
    time::get_fps,
    window::{screen_height, screen_width},
};

use crate::{
    pickup::PickupKind,
    ship::{
        DASH_COOLDOWN, EXPLOSIVE_SHOT_DURATION, HEAVY_CANNON_DURATION, OVERDRIVE_DURATION,
        RAPID_FIRE_DURATION,
    },
    state::GameState,
};

pub fn draw_hud_ui(state: &GameState) {
    let world = &state.world;
    let ship = &world.ship;

    // Regular HUD
    let hud = format!(
        "Score: {} | Wave: {} | Lives: {} | Combo: {:.1}x ({:.1}s) [{}]",
        world.score,
        world.wave,
        world.lives,
        state.world.combo_multiplier(),
        state.world.combo_timer,
        state.world.combo_count
    );
    let hud_x = 16.0;
    let hud_y = screen_height() - 28.0;
    draw_text(&hud, hud_x, hud_y, 20.0, WHITE);

    // Wave timers
    let wave_timer_text = format!("Elapsed: {:.2}", world.wave_timer);
    let total_time_text = format!("Total: {:.2}", world.total_time);
    let average_text = format!(
        "Average: {:.2}",
        world.total_time / (world.wave - 1).max(1) as f32
    );
    let best_text = format!(
        "Best: {:.2}",
        world
            .run_stats
            .wave_times
            .iter()
            .copied()
            .reduce(f32::min)
            .unwrap_or(0.0)
    );
    draw_text(
        &best_text,
        screen_width() - 150.0,
        hud_y - 65.0,
        20.0,
        WHITE,
    );
    draw_text(
        &wave_timer_text,
        screen_width() - 150.0,
        hud_y - 45.0,
        20.0,
        WHITE,
    );
    draw_text(
        &total_time_text,
        screen_width() - 150.0,
        hud_y - 25.0,
        20.0,
        WHITE,
    );
    draw_text(&average_text, screen_width() - 150.0, hud_y, 20.0, WHITE);

    // Dash cooldown bar
    let dash_bar_y = screen_height() - 60.0;
    let dash_bar_w = 100.0;
    let dash_bar_h = 15.0;
    let current_cd = ship.dash_cooldown;
    let dash_cd_progress = dash_bar_w * ((DASH_COOLDOWN - current_cd) / DASH_COOLDOWN);
    let dash_cd_color = if current_cd == 0.0 { SKYBLUE } else { WHITE };
    draw_rectangle_lines(hud_x, dash_bar_y, dash_bar_w, dash_bar_h, 1.0, WHITE);
    draw_rectangle(
        hud_x,
        dash_bar_y,
        dash_cd_progress,
        dash_bar_h,
        dash_cd_color,
    );

    // Buff bars
    let active_buffs = [
        (
            ship.buffs.rapid_fire,
            RAPID_FIRE_DURATION,
            PickupKind::RapidFire.color(),
        ),
        (
            ship.buffs.overdrive,
            OVERDRIVE_DURATION,
            PickupKind::Overdrive.color(),
        ),
        (
            ship.buffs.explosive_shot,
            EXPLOSIVE_SHOT_DURATION,
            PickupKind::ExplosiveShot.color(),
        ),
        (
            ship.buffs.heavy_cannon,
            HEAVY_CANNON_DURATION,
            PickupKind::HeavyCannon.color(),
        ),
    ];
    let mut y = dash_bar_y - 10.0;
    let buff_bar_h = 5.0;
    for (remaining, max_dur, color) in active_buffs {
        if remaining > 0.0 {
            let w = dash_bar_w * (remaining / max_dur);
            draw_rectangle_lines(hud_x, y, dash_bar_w, buff_bar_h, 1.0, WHITE);
            draw_rectangle(hud_x, y, w, buff_bar_h, color);
            y -= 10.0;
        }
    }

    // Shield regen circle
    let shield_regen_radius = 20.0;
    let shield_regen_y = y - dash_bar_h - (shield_regen_radius * 2.0);
    let shield_color = Color::new(0.3, 0.8, 1.0, world.ship.shield.max(0.25));
    draw_circle(
        hud_x + shield_regen_radius,
        shield_regen_y,
        (shield_regen_radius * world.ship.shield).max(5.0),
        shield_color,
    );

    // Draw debug info after/on-top-of the game graphics
    if state.debug_mode {
        let debug_hud = format!(
            "FPS: {} | Speed: {:.0} px/s | Pos: ({:.0}, {:.0}) | Asteroids: {} | Bullets: {} | Seed {}",
            get_fps(),
            ship.body.velocity.length(),
            ship.body.position.x,
            ship.body.position.y,
            world.asteroids.len(),
            world.bullet_projectiles.len(),
            world.seed
        );
        draw_text(&debug_hud, 16.0, 28.0, 20.0, GREEN);
    }
}

pub fn draw_title_screen() {
    let padding = 50.0;
    let title_font_size = 48;
    let title_color = SKYBLUE;
    let y = padding;
    let w = screen_width();
    let title_text = format!("Fasteroids");

    draw_text(
        &title_text,
        x_for_horizontally_centered_text(MeasureTextConfig {
            text: &title_text,
            font_size: title_font_size,
            font_scale: None,
            font: None,
        }),
        y,
        title_font_size as f32,
        title_color,
    );

    let enter_text_font_size = 16;
    let enter_text_1 = format!("Use WASD or arrows to move.");
    let enter_text_2 = format!("Press Space to fire.");
    let enter_text_3 = format!("Press Shift to warp ahead, destroying smaller asteroids.");
    let enter_text_4 = format!("Find powerups to clear the waves faster. Press Enter to start");
    let enter_text_5 = format!("Press Tab to show stats and Esc/P to Pause.");
    draw_multiline_text(
        &enter_text_1,
        x_for_horizontally_centered_text(MeasureTextConfig {
            text: &enter_text_1,
            font_size: enter_text_font_size,
            font_scale: None,
            font: None,
        }),
        y + title_font_size as f32,
        enter_text_font_size as f32,
        None,
        title_color,
    );
}

struct MeasureTextConfig<'a> {
    text: &'a str,
    font_size: u16,
    font_scale: Option<f32>,
    font: Option<&'a Font>,
}

fn x_for_horizontally_centered_text(config: MeasureTextConfig) -> f32 {
    let dim = text::measure_text(
        config.text,
        config.font,
        config.font_size,
        config.font_scale.unwrap_or(1.0),
    );
    let w = screen_width();
    let mid = w / 2.0;

    mid - dim.width / 2.0
}

use crate::{
    asteroid::AsteroidSize,
    stats::{KillSource, RunStats},
};

pub fn draw_stats_panel(stats: &RunStats, x: f32, y: f32) {
    let w = 360.0;
    let h = 195.0;
    draw_rectangle(x, y, w, h, Color::new(0.05, 0.05, 0.08, 0.85));
    draw_rectangle_lines(x, y, w, h, 1.5, GRAY);

    draw_text("KILL BREAKDOWN", x + 16.0, y + 26.0, 22.0, WHITE);
    draw_text(
        "Source       L    M    S   Tot",
        x + 16.0,
        y + 54.0,
        18.0,
        LIGHTGRAY,
    );

    for (i, source) in KillSource::ALL.iter().enumerate() {
        let row_y = y + 80.0 + (i as f32 * 24.0);
        let line = format!(
            "{:<11} {:>3}  {:>3}  {:>3}  {:>4}",
            source.label(),
            stats.get(*source, AsteroidSize::Large),
            stats.get(*source, AsteroidSize::Medium),
            stats.get(*source, AsteroidSize::Small),
            stats.total_for(*source),
        );
        draw_text(&line, x + 16.0, row_y, 18.0, WHITE);
    }

    // Wave timing spread (Best / Avg / Worst)
    let best = stats
        .wave_times
        .iter()
        .copied()
        .reduce(f32::min)
        .unwrap_or(0.0);
    let worst = stats
        .wave_times
        .iter()
        .copied()
        .reduce(f32::max)
        .unwrap_or(0.0);
    let timing = format!(
        "Waves: {} | Best {:.1}s | Avg {:.1}s | Worst {:.1}s",
        stats.wave_times.len(),
        best,
        stats.avg_wave_time(),
        worst,
    );
    draw_text(&timing, x + 16.0, y + 174.0, 16.0, SKYBLUE);
}
