use super::*;

/// Checks the header and returns the samples.
fn decode(wav: &[u8], channels: u16) -> Vec<i32> {
    let u16_at = |i: usize| u16::from_le_bytes([wav[i], wav[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes(wav[i..i + 4].try_into().unwrap());
    assert_eq!(
        (&wav[..4], &wav[8..16], &wav[36..40]),
        (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..])
    );
    assert_eq!(u32_at(4) as usize, wav.len() - 8);
    assert_eq!((u32_at(16), u16_at(20), u16_at(22)), (16, 1, channels));
    assert_eq!((u32_at(24), u32_at(28)), (RATE, RATE * u32::from(channels) * 2));
    assert_eq!((u16_at(32), u16_at(34)), (channels * 2, 16));
    assert_eq!(u32_at(40) as usize, wav.len() - 44);
    let sample = |b: &[u8]| i32::from(i16::from_le_bytes([b[0], b[1]]));
    wav[44..].chunks_exact(2).map(sample).collect()
}

fn peak(samples: &[i32]) -> i32 {
    samples.iter().map(|s| s.abs()).max().unwrap()
}

#[test]
fn effects_are_clean() {
    for sound in Sound::ALL {
        let samples = decode(&sound.wav(), 1);
        let peak = peak(&samples);
        assert!((3_000..=29_500).contains(&peak), "{sound:?} peaks at {peak}");
        assert!(samples[0].abs() < 100, "{sound:?} starts with a click");
        assert!(samples[samples.len() - 1].abs() < 100, "{sound:?} ends with a click");
        // The caller plays a sound at the moment it belongs to.
        let onset = samples.iter().position(|s| s.abs() > peak / 10).unwrap();
        let limit = match sound {
            Sound::Check | Sound::Victory | Sound::Defeat | Sound::Draw => RATE / 40,
            _ => RATE / 400,
        };
        assert!(onset < limit as usize, "{sound:?} starts late");
    }
}

#[test]
fn effects_differ_and_repeat_exactly() {
    let all = Sound::ALL.map(Sound::wav);
    for (i, wav) in all.iter().enumerate() {
        assert!(!all[..i].contains(wav), "{:?} is a copy", Sound::ALL[i]);
        assert_eq!(*wav, Sound::ALL[i].wav());
    }
}

#[test]
fn music_loops_without_a_seam() {
    let samples = decode(&music_wav(), 2);
    let seconds = samples.len() / 2 / RATE as usize;
    assert!((60..=90).contains(&seconds));
    assert!(peak(&samples) < 29_400, "the music is close to clipping");
    let step = |a: usize, b: usize| (samples[a] - samples[b]).abs();
    let count = samples.len();
    for side in 0..2 {
        let total: i32 = (2..count).step_by(2).map(|i| step(i + side, i + side - 2) / 8).sum();
        let usual = total / (count as i32 / 2) * 8;
        let seam = step(side, count - 2 + side);
        assert!(seam <= usual * 4 + 100, "a step of {seam} at the seam, usually {usual}");
    }
}
