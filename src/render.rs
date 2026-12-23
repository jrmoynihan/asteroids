use macroquad::{
    camera::set_camera, camera::set_default_camera, color::BLACK, window::clear_background,
};

use crate::{
    state::{GameState, GameStatus},
    ui::{draw_hud_ui, draw_stats_panel, draw_title_screen},
};

pub fn render_loop(state: &GameState) {
    clear_background(BLACK);

    // World-space pass (shakes on impact)
    set_camera(&state.world.shake.build_camera());
    state.world.draw(state.debug_mode);

    // Screen-space pass (HUD stays rock-steady)
    set_default_camera();
    draw_hud_ui(&state);

    // Menu-level UI
    if state.status == GameStatus::Title {
        draw_title_screen();
    }
    if state.status == GameStatus::Paused
        || state.status == GameStatus::GameOver
        || state.show_stats
    {
        draw_stats_panel(&state.world.run_stats, 0.0, 0.0);
    }
}
