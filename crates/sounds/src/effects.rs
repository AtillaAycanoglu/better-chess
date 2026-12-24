//! The sound effects. Every impact starts at time zero, because the caller
//! plays the sound at the moment the piece lands.

use crate::synth::{pitch, Envelope, Mix, Noise};
use crate::Sound;

/// Loudness targets, as RMS of the loudest tenth of a second.
const QUIET: f32 = 0.05;
const SOFT: f32 = 0.085;
const FULL: f32 = 0.16;
const STING: f32 = 0.13;

const BRASS: [f32; 7] = [1.0, 0.7, 0.5, 0.3, 0.18, 0.1, 0.05];
const DARK: [f32; 4] = [1.0, 0.45, 0.2, 0.06];

pub fn render(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Click => click(),
        Sound::Move => moved(),
        Sound::Castle => castle(),
        Sound::SparkCapture => spark(),
        Sound::IceCapture => ice(),
        Sound::InkCapture => ink(),
        Sound::PlainCapture => plain(),
        Sound::Check => check(),
        Sound::Promote => promote(),
        Sound::LowTime => low_time(),
        Sound::Victory => victory(),
        Sound::Defeat => defeat(),
        Sound::Draw => draw(),
    }
}

fn click() -> Vec<f32> {
    let mut mix = Mix::new(0.045);
    let mut noise = Noise::new(1);
    mix.hiss(&mut noise, 0.0, (2600.0, 1800.0), 0.01, 1.2, 0.8, 0.003);
    mix.ring(0.0, 1250.0, 0.5, 0.006);
    mix.ring(0.0, 620.0, 0.35, 0.008);
    mix.finish(QUIET, 0.01)
}

/// A heavy wooden piece set down on stone.
fn tap(mix: &mut Mix, noise: &mut Noise, at: f32, tune: f32, amp: f32) {
    mix.hiss(noise, at, (2400.0 * tune, 1400.0 * tune), 0.01, 0.8, 0.8 * amp, 0.004);
    mix.drop(at, (210.0 * tune, 125.0 * tune), 0.015, 0.8 * amp, 0.03);
    for (frequency, level, decay) in
        [(395.0, 0.55, 0.022), (880.0, 0.3, 0.014), (1490.0, 0.16, 0.009), (2310.0, 0.08, 0.006)]
    {
        mix.ring(at, frequency * tune, level * amp, decay);
    }
}

fn moved() -> Vec<f32> {
    let mut mix = Mix::new(0.13);
    tap(&mut mix, &mut Noise::new(2), 0.0, 1.0, 1.0);
    mix.finish(SOFT, 0.03)
}

fn castle() -> Vec<f32> {
    let mut mix = Mix::new(0.25);
    let mut noise = Noise::new(3);
    tap(&mut mix, &mut noise, 0.0, 1.06, 0.9);
    tap(&mut mix, &mut noise, 0.105, 0.92, 1.0);
    mix.finish(SOFT, 0.03)
}

/// The blow under every capture.
fn impact(mix: &mut Mix, noise: &mut Noise, amp: f32) {
    mix.hiss(noise, 0.0, (3200.0, 900.0), 0.012, 0.6, 1.6 * amp, 0.012);
    mix.drop(0.0, (260.0, 62.0), 0.03, 1.2 * amp, 0.075);
    mix.drop(0.0, (520.0, 180.0), 0.02, 0.6 * amp, 0.035);
    mix.ring(0.0, 340.0, 0.35 * amp, 0.03);
    mix.ring(0.0, 760.0, 0.2 * amp, 0.018);
}

fn spark() -> Vec<f32> {
    let mut mix = Mix::new(0.5);
    let mut noise = Noise::new(4);
    impact(&mut mix, &mut noise, 1.0);
    // The discharge: a buzz torn up into short bursts.
    let mut at = 0.004;
    while at < 0.2 {
        let fade = (-at / 0.08f32).exp();
        let centre = noise.range(1500.0, 3200.0);
        mix.hiss(&mut noise, at, (centre, centre), 1.0, 2.5, 4.0 * fade, 0.004);
        at += noise.range(0.007, 0.013);
    }
    mix.hiss(&mut noise, 0.0, (5200.0, 3800.0), 0.1, 0.9, 0.7, 0.1);
    // Sparks that keep popping, ever more rarely.
    let mut at = 0.02;
    while at < 0.42 {
        let fade = (-at / 0.2f32).exp();
        let centre = noise.range(2200.0, 6500.0);
        let amp = noise.range(1.5, 6.0) * fade;
        mix.hiss(&mut noise, at, (centre, centre), 1.0, 3.0, amp, 0.002);
        at += noise.range(0.003, 0.012) * (1.0 + at * 7.0);
    }
    mix.finish(FULL, 0.08)
}

fn ice() -> Vec<f32> {
    let mut mix = Mix::new(0.6);
    let mut noise = Noise::new(5);
    impact(&mut mix, &mut noise, 0.9);
    mix.hiss(&mut noise, 0.002, (6000.0, 4200.0), 0.05, 0.8, 1.3, 0.028);
    // The pane breaks at once, then the shards land.
    for i in 0..34 {
        let at = if i < 10 { noise.range(0.0, 0.012) } else { noise.range(0.02, 0.36) };
        let fade = (-at / 0.2f32).exp();
        let frequency = noise.range(1900.0, 5800.0);
        let amp = noise.range(0.12, 0.4) * fade;
        let decay = noise.range(0.015, 0.06);
        // Glass rings on overtones that do not fit together.
        mix.ring(at, frequency, amp, decay);
        mix.ring(at, frequency * 1.53, amp * 0.4, decay * 0.5);
        mix.hiss(&mut noise, at, (frequency, frequency), 1.0, 1.5, amp * 2.0, 0.0015);
    }
    mix.finish(FULL, 0.1)
}

fn ink() -> Vec<f32> {
    let mut mix = Mix::new(0.48);
    let mut noise = Noise::new(6);
    impact(&mut mix, &mut noise, 0.9);
    mix.hiss(&mut noise, 0.003, (2600.0, 380.0), 0.05, 1.4, 2.4, 0.06);
    mix.hiss(&mut noise, 0.03, (500.0, 1300.0), 0.05, 2.5, 1.2, 0.045);
    // Drops: the pitch of a closing bubble rises.
    for i in 0..13 {
        let at = 0.03 + i as f32 * 0.024 + noise.range(0.0, 0.018);
        let fade = (-at / 0.16f32).exp();
        let frequency = noise.range(330.0, 800.0);
        let (amp, decay) = (noise.range(0.35, 0.7) * fade, noise.range(0.012, 0.026));
        mix.drop(at, (frequency, frequency * 2.1), 0.03, amp, decay);
        mix.hiss(&mut noise, at, (1500.0, 800.0), 0.01, 1.5, amp, 0.006);
    }
    mix.finish(FULL, 0.08)
}

fn plain() -> Vec<f32> {
    let mut mix = Mix::new(0.3);
    let mut noise = Noise::new(7);
    impact(&mut mix, &mut noise, 0.7);
    tap(&mut mix, &mut noise, 0.0, 0.78, 1.0);
    mix.finish(STING, 0.06)
}

/// A bell-like struck note.
fn chime(mix: &mut Mix, at: f32, note: f32, amp: f32, decay: f32) {
    let frequency = pitch(note);
    for (ratio, level, length) in
        [(1.0, 1.0, 1.0), (2.0, 0.4, 0.6), (3.0, 0.18, 0.4), (4.2, 0.08, 0.2)]
    {
        mix.ring(at, frequency * ratio, amp * level, decay * length);
    }
}

fn check() -> Vec<f32> {
    let mut mix = Mix::new(0.5);
    // A4 to E flat 5: a tritone, the least restful step there is.
    for (at, note, hold) in [(0.0, 69.0, 0.06), (0.095, 75.0, 0.12)] {
        let env = Envelope { attack: 0.004, hold, release: 0.05 };
        mix.note(at, pitch(note), 0.6, env, &BRASS);
        mix.note(at, pitch(note - 12.0), 0.4, env, &BRASS);
    }
    mix.space(0.25, 0.4);
    mix.finish(STING, 0.1)
}

fn promote() -> Vec<f32> {
    let mut mix = Mix::new(1.1);
    for (i, note) in [62.0, 66.0, 69.0, 74.0, 78.0].into_iter().enumerate() {
        let last = i == 4;
        chime(&mut mix, i as f32 * 0.075, note, 0.6, if last { 0.32 } else { 0.16 });
    }
    chime(&mut mix, 0.3, 74.0, 0.35, 0.3);
    mix.space(0.35, 0.9);
    mix.finish(STING, 0.25)
}

fn low_time() -> Vec<f32> {
    let mut mix = Mix::new(0.7);
    // Three even knocks on a hollow bar, like a clock that wants attention.
    for (i, note) in [76.0, 76.0, 72.0].into_iter().enumerate() {
        let at = i as f32 * 0.15;
        mix.ring(at, pitch(note), 0.8, 0.06);
        mix.ring(at, pitch(note) * 3.9, 0.15, 0.015);
        mix.ring(at, pitch(note - 12.0), 0.4, 0.05);
    }
    mix.space(0.15, 0.4);
    mix.finish(STING * 0.85, 0.1)
}

fn drum(mix: &mut Mix, noise: &mut Noise, at: f32, amp: f32) {
    mix.drop(at, (150.0, 73.4), 0.03, amp, 0.22);
    mix.drop(at, (300.0, 146.8), 0.03, amp * 0.4, 0.12);
    mix.hiss(noise, at, (900.0, 300.0), 0.02, 0.7, amp * 0.6, 0.02);
}

fn victory() -> Vec<f32> {
    let mut mix = Mix::new(2.8);
    let mut noise = Noise::new(8);
    // D major: a call that climbs by two steps into the full chord.
    for (at, notes) in [(0.0, [62.0, 57.0]), (0.17, [66.0, 62.0]), (0.34, [69.0, 66.0])] {
        for note in notes {
            let env = Envelope { attack: 0.015, hold: 0.12, release: 0.05 };
            mix.note(at, pitch(note), 0.5, env, &BRASS);
        }
    }
    for (note, amp) in
        [(50.0, 0.5), (57.0, 0.4), (62.0, 0.4), (66.0, 0.4), (69.0, 0.35), (74.0, 0.5)]
    {
        let env = Envelope { attack: 0.025, hold: 0.95, release: 0.28 };
        mix.note(0.55, pitch(note), amp, env, &BRASS);
    }
    drum(&mut mix, &mut noise, 0.0, 0.7);
    drum(&mut mix, &mut noise, 0.55, 1.2);
    for (i, note) in [81.0, 86.0, 90.0].into_iter().enumerate() {
        chime(&mut mix, 0.62 + i as f32 * 0.09, note, 0.16, 0.4);
    }
    mix.space(0.35, 1.4);
    mix.finish(STING, 0.5)
}

fn defeat() -> Vec<f32> {
    let mut mix = Mix::new(3.0);
    let mut noise = Noise::new(9);
    // D minor, falling step by step onto a low cluster.
    for (at, note, hold) in [(0.0, 65.0, 0.32), (0.4, 64.0, 0.32), (0.8, 61.0, 0.4)] {
        let env = Envelope { attack: 0.03, hold, release: 0.12 };
        mix.note(at, pitch(note), 0.55, env, &DARK);
        mix.note(at, pitch(note - 8.0), 0.35, env, &DARK);
    }
    for (note, amp) in [(38.0, 0.6), (45.0, 0.4), (50.0, 0.5), (53.0, 0.45), (57.0, 0.2)] {
        let env = Envelope { attack: 0.05, hold: 0.7, release: 0.35 };
        mix.note(1.3, pitch(note), amp, env, &DARK);
    }
    mix.drop(1.3, (146.8, 55.0), 0.5, 0.5, 0.5);
    drum(&mut mix, &mut noise, 1.3, 0.8);
    mix.space(0.4, 1.6);
    mix.finish(STING * 0.9, 0.6)
}

fn draw() -> Vec<f32> {
    let mut mix = Mix::new(2.0);
    // Fourths and fifths without a third: neither major nor minor.
    let env = Envelope { attack: 0.02, hold: 0.25, release: 0.12 };
    for note in [62.0, 67.0] {
        mix.note(0.0, pitch(note), 0.5, env, &DARK);
    }
    let env = Envelope { attack: 0.03, hold: 0.55, release: 0.25 };
    for note in [50.0, 57.0, 62.0, 64.0] {
        mix.note(0.38, pitch(note), 0.45, env, &DARK);
    }
    chime(&mut mix, 0.0, 74.0, 0.2, 0.25);
    chime(&mut mix, 0.38, 76.0, 0.2, 0.35);
    mix.space(0.35, 1.2);
    mix.finish(STING * 0.9, 0.4)
}
