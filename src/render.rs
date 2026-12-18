use macroquad::{color::BLACK, window::clear_background};

use crate::{ui::draw_hud_ui, world::World};

pub fn render_loop(world: &World, debug_mode: bool) {
    clear_background(BLACK);
    world.draw(debug_mode);
    draw_hud_ui(world, debug_mode);
}
