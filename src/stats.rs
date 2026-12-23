// src/stats.rs
use crate::asteroid::AsteroidSize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KillSource {
    Fire = 0,
    DashExplosion = 1,
    ExplosiveShot = 2,
}

impl KillSource {
    pub const ALL: [Self; 3] = [Self::Fire, Self::DashExplosion, Self::ExplosiveShot];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fire => "Fire",
            Self::DashExplosion => "Dash",
            Self::ExplosiveShot => "Explosive",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct RunStats {
    // [KillSource][AsteroidSize]: Large = 0, Medium = 1, Small = 2
    counts: [[u32; 3]; 3],
    pub wave_times: Vec<f32>,
}

impl RunStats {
    pub fn new() -> Self {
        Self {
            counts: [[0, 0, 0], [0, 0, 0], [0, 0, 0]],
            wave_times: Vec::new(),
        }
    }
    pub fn record_kill(&mut self, source: KillSource, size: AsteroidSize) {
        let size_idx = match size {
            AsteroidSize::Large => 0,
            AsteroidSize::Medium => 1,
            AsteroidSize::Small => 2,
        };
        self.counts[source as usize][size_idx] += 1;
    }

    pub fn get(&self, source: KillSource, size: AsteroidSize) -> u32 {
        let size_idx = match size {
            AsteroidSize::Large => 0,
            AsteroidSize::Medium => 1,
            AsteroidSize::Small => 2,
        };
        self.counts[source as usize][size_idx]
    }

    pub fn total_for(&self, source: KillSource) -> u32 {
        self.counts[source as usize].iter().sum()
    }

    pub fn avg_wave_time(&self) -> f32 {
        if self.wave_times.is_empty() {
            0.0
        } else {
            self.wave_times.iter().sum::<f32>() / self.wave_times.len() as f32
        }
    }
}
