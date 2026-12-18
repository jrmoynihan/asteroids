use macroquad::{
    color::{GREEN, SKYBLUE, WHITE},
    shapes::{draw_rectangle, draw_rectangle_lines},
    text::draw_text,
    time::get_fps,
    window::screen_height,
};

use crate::{ship::DASH_COOLDOWN, world::World};

pub fn draw_hud_ui(world: &World, debug_mode: bool) {
    let ship = &world.ship;

    // Regular HUD
    let hud = format!(
        "Score: {} | Wave: {} | Lives: {}",
        world.score, world.wave, world.lives
    );
    let hud_x = 16.0;
    draw_text(&hud, hud_x, screen_height() - 28.0, 20.0, WHITE);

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

    // Draw debug info after/on-top-of the game graphics
    if debug_mode {
        let debug_hud = format!(
            "FPS: {} | Speed: {:.0} px/s | Pos: ({:.0}, {:.0}) | Asteroids {} | Bullets {}",
            get_fps(),
            ship.body.velocity.length(),
            ship.body.position.x,
            ship.body.position.y,
            world.asteroids.len(),
            world.bullet_projectiles.len()
        );
        draw_text(&debug_hud, 16.0, 28.0, 20.0, GREEN);
    }
}
