//! Building blocks shared by the effects and the music.

use crate::RATE;
use std::f32::consts::{PI, TAU};

pub const DT: f32 = 1.0 / RATE as f32;

/// Peaks never go above this.
pub const PEAK: f32 = 0.9;

/// Seconds to samples.
pub fn samples(seconds: f32) -> usize {
    (seconds * RATE as f32) as usize
}

/// Frequency of a MIDI note.
pub fn pitch(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// What an exponential decay is multiplied with on each sample. It falls to
/// 1/e in `time` seconds.
pub fn decay_step(time: f32) -> f32 {
    (-DT / time).exp()
}

/// Small seeded generator (xorshift), so every start of the game sounds the same.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Noise {
        Noise(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// From -1 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / 2_147_483_648.0
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() * 0.5 + 0.5)
    }
}

/// State variable filter that stays stable while its frequency moves.
#[derive(Default)]
struct BandPass {
    a: f32,
    b: f32,
    g: f32,
    k: f32,
}

impl BandPass {
    fn tune(&mut self, frequency: f32, q: f32) {
        self.g = (PI * frequency * DT).tan();
        self.k = 1.0 / q;
    }

    /// Gain 1 at the centre.
    fn run(&mut self, input: f32) -> f32 {
        let band = (self.a + self.g * (input - self.b)) / (1.0 + self.g * (self.g + self.k));
        let low = self.b + self.g * band;
        self.a = 2.0 * band - self.a;
        self.b = 2.0 * low - self.b;
        band * self.k
    }
}

/// A mono sound being mixed. Times are in seconds, decays are the time to
/// fall to 1/e.
pub struct Mix {
    pub data: Vec<f32>,
}

impl Mix {
    pub fn new(seconds: f32) -> Mix {
        Mix { data: vec![0.0; samples(seconds)] }
    }

    fn from(&mut self, at: f32) -> &mut [f32] {
        let start = samples(at).min(self.data.len());
        &mut self.data[start..]
    }

    /// A struck body: a sine that dies away.
    pub fn ring(&mut self, at: f32, frequency: f32, amp: f32, decay: f32) {
        self.drop(at, (frequency, frequency), 1.0, amp, decay);
    }

    /// Like `ring`, but the pitch slides from one frequency to another.
    pub fn drop(&mut self, at: f32, (from, to): (f32, f32), slide: f32, amp: f32, decay: f32) {
        let (fall, slide) = (decay_step(decay), decay_step(slide));
        let (mut phase, mut level, mut offset) = (0.0f32, amp, from - to);
        for out in self.from(at) {
            *out += (phase * TAU).sin() * level;
            phase = (phase + (to + offset) * DT).fract();
            offset *= slide;
            level *= fall;
            if level.abs() < 1e-5 {
                break;
            }
        }
    }

    /// Band-passed noise that jumps in and dies away. The band slides like in `drop`.
    #[allow(clippy::too_many_arguments)]
    pub fn hiss(
        &mut self,
        noise: &mut Noise,
        at: f32,
        (from, to): (f32, f32),
        slide: f32,
        q: f32,
        amp: f32,
        decay: f32,
    ) {
        const BLOCK: usize = 32;
        let fall = decay_step(decay);
        let mut filter = BandPass::default();
        let mut level = amp;
        for (i, block) in self.from(at).chunks_mut(BLOCK).enumerate() {
            let t = (i * BLOCK) as f32 * DT;
            filter.tune(to + (from - to) * (-t / slide).exp(), q);
            for out in block {
                *out += filter.run(noise.next()) * level;
                level *= fall;
            }
            if level < 1e-5 {
                break;
            }
        }
    }

    /// A held note of `harmonics` (amplitudes from the first up). The high
    /// ones arrive later and leave earlier, as on a brass instrument.
    pub fn note(&mut self, at: f32, frequency: f32, amp: f32, env: Envelope, harmonics: &[f32]) {
        let length = samples(env.hold + env.release * 5.0);
        for (i, &strength) in harmonics.iter().enumerate() {
            let n = (i + 1) as f32;
            let attack = env.attack * (1.0 + 0.35 * i as f32);
            // Two slightly detuned copies keep the note alive.
            for detune in [0.9985, 1.0015] {
                let step = frequency * n * detune * DT;
                let release = decay_step(env.release / n.sqrt());
                // Turning a vector is much faster than calling `sin` on every sample.
                let (turn_y, turn_x) = (step * TAU).sin_cos();
                let (mut x, mut y, mut tail) = (strength * amp * 0.5, 0.0f32, 1.0);
                for (s, out) in self.from(at).iter_mut().take(length).enumerate() {
                    let t = s as f32 * DT;
                    let rise = (t / attack).min(1.0);
                    if t > env.hold {
                        tail *= release;
                    }
                    *out += y * rise * rise * (3.0 - 2.0 * rise) * tail;
                    (x, y) = (x * turn_x - y * turn_y, x * turn_y + y * turn_x);
                }
            }
        }
    }

    /// Mixes in some reverb.
    pub fn space(&mut self, amount: f32, time: f32) {
        let mut reverb = Reverb::new(time);
        for out in &mut self.data {
            let (left, right) = reverb.run(*out, *out);
            *out += (left + right) * 0.5 * amount;
        }
    }

    /// Brings the loudest moment to `level`, rounds off peaks and fades the ends.
    pub fn finish(mut self, level: f32, fade_out: f32) -> Vec<f32> {
        let gain = level / loudest(&self.data).max(1e-6);
        let (count, fade_in, fade_out) = (self.data.len(), samples(0.0006), samples(fade_out));
        for (i, out) in self.data.iter_mut().enumerate() {
            let start = (i as f32 / fade_in as f32).min(1.0);
            let end = ((count - 1 - i) as f32 / fade_out as f32).min(1.0);
            *out = soft_clip(*out * gain) * start * end * end;
        }
        self.data
    }
}

#[derive(Clone, Copy)]
pub struct Envelope {
    pub attack: f32,
    pub hold: f32,
    pub release: f32,
}

/// Leaves quiet samples alone and bends loud ones towards `PEAK`.
fn soft_clip(x: f32) -> f32 {
    const KNEE: f32 = 0.5;
    if x.abs() <= KNEE {
        return x;
    }
    let room = PEAK - KNEE;
    x.signum() * (KNEE + room * ((x.abs() - KNEE) / room).tanh())
}

/// RMS of the loudest tenth of a second, without the lows that ears and small
/// speakers hardly notice.
fn loudest(data: &[f32]) -> f32 {
    let window = samples(0.1);
    let keep = decay_step(1.0 / (TAU * 150.0));
    let (mut low, mut sum, mut max) = (0.0, 0.0f64, 0.0f64);
    let mut power = Vec::with_capacity(data.len());
    for (i, &x) in data.iter().enumerate() {
        low = x + (low - x) * keep;
        let high = f64::from(x - low).powi(2);
        power.push(high);
        sum += high;
        if i >= window {
            sum -= power[i - window];
        }
        max = max.max(sum);
    }
    (max / window as f64).sqrt() as f32
}

/// Four delay lines that feed each other, with damped highs.
pub struct Reverb {
    lines: [Vec<f32>; 4],
    places: [usize; 4],
    gains: [f32; 4],
    damped: [f32; 4],
}

impl Reverb {
    /// `time` is how long it takes to fall by 60 dB.
    pub fn new(time: f32) -> Reverb {
        let lengths = [1429, 1777, 2137, 2593];
        Reverb {
            lines: lengths.map(|n| vec![0.0; n]),
            places: [0; 4],
            gains: lengths.map(|n| 0.001f32.powf(n as f32 * DT / time)),
            damped: [0.0; 4],
        }
    }

    /// Returns only the reverb, without the input.
    pub fn run(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut out = [0.0; 4];
        for (i, out) in out.iter_mut().enumerate() {
            let delayed = self.lines[i][self.places[i]];
            self.damped[i] += (delayed - self.damped[i]) * 0.45;
            *out = self.damped[i] * self.gains[i];
        }
        let [a, b, c, d] = out;
        let input = [left, right, left, right];
        let mixed = [a + b + c + d, a - b + c - d, a + b - c - d, a - b - c + d];
        for i in 0..4 {
            self.lines[i][self.places[i]] = input[i] * 0.5 + mixed[i] * 0.5;
            self.places[i] += 1;
            if self.places[i] == self.lines[i].len() {
                self.places[i] = 0;
            }
        }
        (a + c, b + d)
    }
}
