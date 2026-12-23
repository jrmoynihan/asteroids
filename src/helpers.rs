use macroquad::{
    color::Color,
    math::{Vec2, vec2},
    rand::gen_range,
    shapes::draw_triangle_lines,
    window::{screen_height, screen_width},
};

pub fn random_screen_pos() -> Vec2 {
    Vec2::new(
        gen_range(0.0, screen_width()),
        gen_range(0.0, screen_height()),
    )
}

/// Returns screen-wrap offset vectors (always includes Vec2::ZERO)
/// for any entity whose visual bounding circle crosses a screen edge.
pub fn wrap_offsets(pos: Vec2, visual_radius: f32) -> Vec<Vec2> {
    let w = screen_width();
    let h = screen_height();

    let mut xs = vec![0.0];
    if pos.x < visual_radius {
        xs.push(w);
    } else if pos.x > w - visual_radius {
        xs.push(-w);
    }

    let mut ys = vec![0.0];
    if pos.y < visual_radius {
        ys.push(h);
    } else if pos.y > h - visual_radius {
        ys.push(-h);
    }

    let mut offsets = Vec::with_capacity(xs.len() * ys.len());
    for &ox in &xs {
        for &oy in &ys {
            offsets.push(vec2(ox, oy));
        }
    }
    offsets
}

pub fn tick_down(timer: &mut f32, dt: f32) {
    *timer = (*timer - dt).max(0.0);
}

pub fn draw_local_triangle(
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
