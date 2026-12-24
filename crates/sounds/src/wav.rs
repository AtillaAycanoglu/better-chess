use crate::RATE;

/// Packs samples between -1 and 1 as a 16-bit PCM WAV file. Channels are interleaved.
pub fn encode(samples: &[f32], channels: u16) -> Vec<u8> {
    let data_len = samples.len() as u32 * 2;
    let frame = channels * 2;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend(b"RIFF");
    out.extend((36 + data_len).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(channels.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * u32::from(frame)).to_le_bytes());
    out.extend(frame.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data_len.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| ((s * 32767.0).round() as i16).to_le_bytes()));
    out
}
