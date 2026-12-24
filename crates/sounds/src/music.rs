//! The background music: 24 slow bars in D minor. Notes that ring past the
//! end are written into the start, so the loop has no seam.

use crate::synth::{decay_step, pitch, samples, Reverb, DT, PEAK};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const BEAT: f32 = 60.0 / 72.0;
const CHORD_BEATS: usize = 8;
/// -24 dBFS.
const LEVEL: f32 = 0.063;
const TABLE: usize = 2048;

struct Chord {
    bass: u8,
    pad: [u8; 4],
}

/// Three phrases of four chords. The second is lighter, the third turns back
/// home through E flat and a real dominant.
const CHORDS: [Chord; 12] = [
    Chord { bass: 38, pad: [50, 53, 57, 64] },
    Chord { bass: 34, pad: [46, 53, 57, 62] },
    Chord { bass: 31, pad: [43, 50, 58, 65] },
    Chord { bass: 33, pad: [45, 52, 57, 62] },
    Chord { bass: 41, pad: [53, 57, 60, 64] },
    Chord { bass: 40, pad: [48, 55, 62, 64] },
    Chord { bass: 31, pad: [43, 50, 57, 58] },
    Chord { bass: 33, pad: [45, 52, 60, 67] },
    Chord { bass: 38, pad: [50, 57, 62, 65] },
    Chord { bass: 39, pad: [51, 55, 58, 62] },
    Chord { bass: 34, pad: [46, 55, 58, 62] },
    Chord { bass: 33, pad: [45, 52, 55, 61] },
];

/// The plucked motif: beat, note, strength.
const PLUCKS: [(f32, u8, f32); 30] = [
    // A question that falls and turns, answered a little differently each time.
    (2.0, 69, 1.0),
    (3.5, 64, 0.7),
    (4.0, 65, 0.8),
    (10.0, 69, 0.9),
    (11.5, 62, 0.7),
    (18.0, 70, 1.0),
    (19.5, 65, 0.7),
    (20.0, 67, 0.8),
    (22.5, 62, 0.5),
    (27.0, 64, 0.8),
    (28.5, 57, 0.6),
    // Lower and more open.
    (34.0, 60, 0.8),
    (36.0, 64, 0.7),
    (38.5, 67, 0.7),
    (43.0, 62, 0.8),
    (44.5, 55, 0.6),
    (52.0, 58, 0.8),
    (53.5, 62, 0.6),
    (54.0, 57, 0.7),
    (60.5, 64, 0.6),
    // The question again, closer together.
    (66.0, 69, 1.0),
    (67.5, 64, 0.7),
    (68.0, 65, 0.8),
    (70.5, 74, 0.6),
    (74.0, 70, 0.9),
    (75.5, 67, 0.7),
    (82.0, 67, 0.8),
    (83.5, 62, 0.7),
    (90.0, 64, 0.8),
    (91.5, 61, 0.7),
];

/// Interleaved stereo that wraps around at its end.
struct Loop {
    data: Vec<[f32; 2]>,
}

impl Loop {
    /// Adds a sound that starts at `beat`. `pan` goes from -1 to 1.
    fn add(&mut self, beat: f32, pan: f32, length: f32, mut sample: impl FnMut(usize) -> f32) {
        let angle = (pan + 1.0) * PI / 4.0;
        let (right, left) = angle.sin_cos();
        let count = self.data.len();
        let mut place = samples(beat * BEAT) % count;
        for i in 0..samples(length) {
            let value = sample(i);
            let out = &mut self.data[place];
            out[0] += value * left;
            out[1] += value * right;
            place += 1;
            if place == count {
                place = 0;
            }
        }
    }
}

/// One cycle of a wave with these harmonics, plus the first sample again.
fn table(harmonics: &[f32]) -> Vec<f32> {
    let point = |i: usize| {
        let x = i as f32 / TABLE as f32 * TAU;
        harmonics.iter().enumerate().map(|(n, a)| (x * (n + 1) as f32).sin() * a).sum()
    };
    (0..=TABLE).map(|i| point(i % TABLE)).collect()
}

fn read(table: &[f32], phase: f32) -> f32 {
    let x = phase * TABLE as f32;
    let i = x as usize & (TABLE - 1);
    table[i] + (table[i + 1] - table[i]) * x.fract()
}

fn pads(music: &mut Loop) {
    let dark = table(&[1.0, 0.3, 0.1, 0.03]);
    let warm = table(&[1.0, 0.5, 0.35, 0.2, 0.13, 0.08, 0.04]);
    // Each chord swells in while the last one leaves.
    let (length, rise) = (CHORD_BEATS as f32 * BEAT, 2.4);
    for (c, chord) in CHORDS.iter().enumerate() {
        for (v, &note) in chord.pad.iter().enumerate() {
            for side in [-1.0f32, 1.0] {
                let step = pitch(f32::from(note) + side * 0.045) * DT;
                let mut phase = 0.37 * v as f32 + if side > 0.0 { 0.25 } else { 0.0 };
                phase = phase.fract();
                let amp = 0.16 - 0.018 * v as f32;
                // The colour opens and closes once per chord, at another time for each voice.
                let colour_step = TAU / (length * (1.0 + 0.23 * v as f32)) * DT;
                let (mut level, mut colour) = (0.0, 0.0);
                music.add((c * CHORD_BEATS) as f32, side * 0.6, length + rise, |i| {
                    if i % 64 == 0 {
                        let t = i as f32 * DT;
                        let edge = (t / rise).min((length + rise - t) / rise).clamp(0.0, 1.0);
                        level = (edge * FRAC_PI_2).sin().powi(2) * amp;
                        colour = 0.35 - 0.35 * (i as f32 * colour_step + v as f32).cos();
                    }
                    let (a, b) = (read(&dark, phase), read(&warm, phase));
                    phase += step;
                    if phase >= 1.0 {
                        phase -= 1.0;
                    }
                    (a + (b - a) * colour) * level
                });
            }
        }
    }
}

/// A soft low heartbeat on the root.
fn pulse(music: &mut Loop) {
    // Enough overtones to be heard on small speakers.
    let wave = table(&[1.0, 0.55, 0.25, 0.08]);
    for (c, chord) in CHORDS.iter().enumerate() {
        let step = pitch(f32::from(chord.bass)) * DT;
        for beat in 0..CHORD_BEATS {
            // It holds its breath at the start of the second phrase.
            let amp = match (c, beat) {
                (4 | 5, 1..) => continue,
                (_, 0) => 0.42,
                (_, 4) => 0.34,
                (_, 3 | 7) => 0.2,
                (8.., 2 | 6) => 0.16,
                _ => continue,
            };
            let (mut phase, mut level) = (0.0, amp);
            let fall = decay_step(0.32);
            music.add((c * CHORD_BEATS + beat) as f32, 0.0, 2.0, |i| {
                let rise = (i as f32 * DT / 0.018).min(1.0);
                let value = read(&wave, phase) * level * rise;
                phase = (phase + step).fract();
                level *= fall;
                value
            });
        }
    }
}

fn plucks(music: &mut Loop) {
    let body = table(&[1.0, 0.25, 0.12]);
    let bite = table(&[0.0, 0.5, 0.5, 0.35, 0.25, 0.12]);
    for (n, &(beat, note, strength)) in PLUCKS.iter().enumerate() {
        let pan = if n % 2 == 0 { -0.3 } else { 0.3 };
        // Two echoes, each on the other side.
        for (echo, amp) in [0.26, 0.1, 0.045].into_iter().enumerate() {
            let step = pitch(f32::from(note)) * DT;
            let (slow, fast) = (decay_step(0.55), decay_step(0.09));
            let mut phase = 0.0;
            let mut long = amp * strength;
            let mut short = long * if echo == 0 { 0.7 } else { 0.3 };
            let pan = if echo % 2 == 0 { pan } else { -pan };
            music.add(beat + echo as f32 * 0.75, pan, 3.5, |i| {
                let rise = (i as f32 * DT / 0.004).min(1.0);
                let value = (read(&body, phase) * long + read(&bite, phase) * short) * rise;
                phase = (phase + step).fract();
                long *= slow;
                short *= fast;
                value
            });
        }
    }
}

/// Interleaved stereo samples.
pub fn render() -> Vec<f32> {
    let beats = CHORDS.len() * CHORD_BEATS;
    let mut music = Loop { data: vec![[0.0; 2]; samples(beats as f32 * BEAT)] };
    pads(&mut music);
    pulse(&mut music);
    plucks(&mut music);

    let mut data = music.data;
    let mut reverb = Reverb::new(2.6);
    // The end of the loop fills the reverb before the start is heard.
    for &[left, right] in &data[data.len() - samples(6.0)..] {
        reverb.run(left, right);
    }
    let mut sum = 0.0;
    for frame in &mut data {
        let (left, right) = reverb.run(frame[0], frame[1]);
        *frame = [frame[0] + left * 0.35, frame[1] + right * 0.35];
        sum += f64::from(frame[0] * frame[0] + frame[1] * frame[1]);
    }
    let gain = LEVEL / (sum / (data.len() * 2) as f64).sqrt() as f32;
    data.into_iter().flatten().map(|x| (x * gain).clamp(-PEAK, PEAK)).collect()
}
