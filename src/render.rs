use macroquad::{
    camera::set_default_camera, color::BLACK, experimental::scene::set_camera,
    window::clear_background,
};

use crate::{ui::draw_hud_ui, world::World};

pub fn render_loop(world: &World, debug_mode: bool) {
    clear_background(BLACK);

    // World-space pass (shakes on impact)
    set_camera(1, Some(world.shake.build_camera()));
    world.draw(debug_mode);

    // Screen-space pass (HUD stays rock-steady)
    set_default_camera();
    draw_hud_ui(world, debug_mode);
}
