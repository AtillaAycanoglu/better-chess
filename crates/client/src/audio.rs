//! Plays the music and the sounds that the screens ask for through `Ui`.

use crate::settings::Settings;
use crate::ui::Ui;
use macroquad::audio::{self, PlaySoundParams};
use macroquad::time::get_frame_time;
use sounds::Sound;
use std::sync::mpsc;

/// Seconds between playing a sound and hearing it. This is the length of
/// quad-snd's buffer, 4096 samples.
pub const LATENCY: f32 = 0.09;
/// Loudness of the music and the sounds at full volume.
const MUSIC_GAIN: f32 = 1.6;
const SOUND_GAIN: f32 = 0.8;

pub struct Audio {
    /// Finished sounds from the thread that computes them; `None` is the music.
    made: mpsc::Receiver<(Option<Sound>, Vec<u8>)>,
    sounds: Vec<(Sound, audio::Sound)>,
    /// How many of `Sound::ALL` have come from the thread, playable or not.
    arrived: usize,
    music: Option<audio::Sound>,
    music_volume: u8,
    /// Sounds to play and the seconds until then.
    waiting: Vec<(Sound, f32)>,
}

impl Audio {
    /// Starts computing the sounds. The game can run meanwhile.
    pub fn new() -> Audio {
        let (send, made) = mpsc::channel();
        std::thread::spawn(move || {
            // Sending only fails once the game is closing.
            for sound in Sound::ALL {
                let _ = send.send((Some(sound), sound.wav()));
            }
            let _ = send.send((None, sounds::music_wav()));
        });
        Audio {
            made,
            sounds: Vec::new(),
            arrived: 0,
            music: None,
            music_volume: 0,
            waiting: Vec::new(),
        }
    }

    /// How many of `Sound::ALL` are finished. The music is not counted.
    pub fn arrived(&self) -> usize {
        self.arrived
    }

    /// Call once per frame.
    pub async fn update(&mut self, ui: &mut Ui, settings: &Settings) {
        loop {
            let (sound, wav) = match self.made.try_recv() {
                Ok(made) => made,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    // Nothing more will come, even if the thread broke down.
                    self.arrived = Sound::ALL.len();
                    break;
                }
            };
            self.arrived += usize::from(sound.is_some());
            let Ok(loaded) = audio::load_sound_from_bytes(&wav).await else { continue };
            match sound {
                Some(sound) => self.sounds.push((sound, loaded)),
                None => {
                    let volume = gain(settings.music) * MUSIC_GAIN;
                    audio::play_sound(&loaded, PlaySoundParams { looped: true, volume });
                    self.music_volume = settings.music;
                    self.music = Some(loaded);
                }
            }
        }
        if let (Some(music), true) = (&self.music, self.music_volume != settings.music) {
            audio::set_sound_volume(music, gain(settings.music) * MUSIC_GAIN);
            self.music_volume = settings.music;
        }

        self.waiting.append(&mut ui.sounds);
        let volume = gain(settings.sounds) * SOUND_GAIN;
        let dt = get_frame_time();
        self.waiting.retain_mut(|(sound, delay)| {
            if *delay > 0.0 {
                *delay -= dt;
                return true;
            }
            if let Some((_, loaded)) = self.sounds.iter().find(|(s, _)| s == sound) {
                audio::play_sound(loaded, PlaySoundParams { looped: false, volume });
            }
            false
        });
    }
}

/// Volume from 0 to 100 as a factor. Squared, because ears hear it that way.
fn gain(volume: u8) -> f32 {
    (f32::from(volume) / 100.0).powi(2)
}
