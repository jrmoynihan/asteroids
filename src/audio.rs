use macroquad::audio::{PlaySoundParams, Sound, load_sound, play_sound};
use macroquad::rand::gen_range;

pub struct SoundBank {
    pub shoot: Option<Sound>,
    pub dash: Option<Sound>,
    pub shatter: Option<Sound>,
    pub explode: Option<Sound>,
    pub hit: Option<Sound>,
}

impl SoundBank {
    pub async fn load() -> Self {
        Self {
            shoot: load_sound("assets/shoot.wav").await.ok(),
            dash: load_sound("assets/dash.wav").await.ok(),
            shatter: load_sound("assets/shatter.wav").await.ok(),
            explode: load_sound("assets/explode.wav").await.ok(),
            hit: load_sound("assets/hit.wav").await.ok(),
        }
    }

    pub fn play(&self, sound: &Option<Sound>, base_volume: f32) {
        if let Some(s) = sound {
            // Subtle volume jitter prevents rapid sounds from feeling mechanical
            let volume = (base_volume * gen_range(0.85, 1.0)).clamp(0.0, 1.0);
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }
}
