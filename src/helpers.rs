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
