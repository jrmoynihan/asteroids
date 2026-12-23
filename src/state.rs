use crate::{audio::SoundBank, input::InputState, world::World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Title,
    Playing,
    Paused,
    GameOver,
}

pub struct GameState {
    pub seed: Option<u64>,
    pub status: GameStatus,
    pub accumulator: f32,
    pub debug_mode: bool,
    pub show_stats: bool,
    pub throttle_fps: bool,
    pub high_score: u32,
    pub world: World,
    pub sounds: SoundBank,
    pub input: InputState,
}

impl GameState {
    pub async fn new(seed: Option<u64>) -> Self {
        Self {
            seed,
            status: GameStatus::Title,
            accumulator: 0.0,
            debug_mode: false,
            show_stats: false,
            throttle_fps: false,
            high_score: load_high_score(),
            world: World::new(seed),
            sounds: SoundBank::load().await,
            input: InputState::new(),
        }
    }

    pub fn reset_world(&mut self) {
        self.world = World::new(self.seed);
        self.accumulator = 0.0;
    }
}

const HIGH_SCORE_PATH: &str = "high_score.txt";

fn load_high_score() -> u32 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(HIGH_SCORE_PATH)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

pub fn save_high_score(score: u32) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::fs::write(HIGH_SCORE_PATH, score.to_string());
    }
}
