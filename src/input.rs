use macroquad::input::{KeyCode, is_key_down, is_key_pressed};

#[derive(Debug, Default, Clone, Copy)]
pub struct InputState {
    pub turn: f32,   // -1.0 (left), 0.0, +1.0 (right)
    pub thrust: f32, // -1.0 (reverse), 0.0, +1.0 (forward)
    pub fire: bool,
    pub dash_pressed: bool,
    pub tab_pressed: bool,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_keyboard(&mut self) -> Self {
        let mut turn = 0.0;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            turn -= 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            turn += 1.0;
        }

        let mut thrust = 0.0;
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            thrust += 1.0;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            thrust -= 1.0;
        }

        if is_key_pressed(KeyCode::Tab) {
            self.tab_pressed = !self.tab_pressed
        }

        Self {
            turn,
            thrust,
            fire: is_key_down(KeyCode::Space),
            dash_pressed: is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift),
            tab_pressed: self.tab_pressed,
        }
    }
}
