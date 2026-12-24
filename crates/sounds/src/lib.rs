//! Every sound of the game, computed from scratch. No recordings or samples
//! are used, so there is nothing to license.

mod effects;
mod music;
mod synth;
mod wav;

/// Samples per second of everything in this crate.
pub const RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A menu button.
    Click,
    /// A piece lands on an empty square.
    Move,
    /// Two pieces land.
    Castle,
    /// A piece is taken, with the sound of the chosen effect.
    SparkCapture,
    IceCapture,
    InkCapture,
    /// A piece is taken while the effects are reduced or off.
    PlainCapture,
    Check,
    Promote,
    /// The player's clock is about to run out.
    LowTime,
    Victory,
    Defeat,
    Draw,
}

impl Sound {
    pub const ALL: [Sound; 13] = [
        Sound::Click,
        Sound::Move,
        Sound::Castle,
        Sound::SparkCapture,
        Sound::IceCapture,
        Sound::InkCapture,
        Sound::PlainCapture,
        Sound::Check,
        Sound::Promote,
        Sound::LowTime,
        Sound::Victory,
        Sound::Defeat,
        Sound::Draw,
    ];

    /// The sound as a complete WAV file.
    pub fn wav(self) -> Vec<u8> {
        wav::encode(&effects::render(self), 1)
    }
}

/// Quiet background music as a complete WAV file that loops without a seam.
pub fn music_wav() -> Vec<u8> {
    wav::encode(&music::render(), 2)
}

#[cfg(test)]
mod tests;
