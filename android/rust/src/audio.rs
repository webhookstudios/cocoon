//! Sound the phone has already decoded (16-bit WAV, written by the app) turned into MP3 or FLAC.

use std::io::Read;
use std::path::Path;

use mp3lame_encoder::{Bitrate, Builder, FlushNoGap, InterleavedPcm, MonoPcm, Quality};

use crate::tasks::Task;

pub struct Pcm {
    pub rate: u32,
    pub channels: u16,
    /// Interleaved samples.
    pub samples: Vec<i16>,
}

/// Reads a 16-bit PCM WAV file.
pub fn read_wav(path: &Path) -> Result<Pcm, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).and_then(|mut f| f.read_to_end(&mut bytes)).map_err(|e| format!("Couldn't read the sound: {e}"))?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("The decoded sound isn't a WAV file".into());
    }
    let (mut rate, mut channels, mut bits) = (0_u32, 0_u16, 0_u16);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let len = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap_or_default()) as usize;
        let body = at + 8;
        if id == b"fmt " && body + 16 <= bytes.len() {
            channels = u16::from_le_bytes([bytes[body + 2], bytes[body + 3]]);
            rate = u32::from_le_bytes(bytes[body + 4..body + 8].try_into().unwrap_or_default());
            bits = u16::from_le_bytes([bytes[body + 14], bytes[body + 15]]);
        } else if id == b"data" {
            if bits != 16 || channels == 0 || rate == 0 {
                return Err("The decoded sound is in a form Cocoon doesn't expect".into());
            }
            // A length the writer couldn't fill in (0 or too long) means "to the end".
            let end = if len == 0 || body + len > bytes.len() { bytes.len() } else { body + len };
            let samples = bytes[body..end].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            return Ok(Pcm { rate, channels, samples });
        }
        at = body + len + (len & 1);
    }
    Err("The decoded sound has no samples".into())
}

fn kbps(q: &str) -> Bitrate {
    match q {
        "high" => Bitrate::Kbps320,
        "small" => Bitrate::Kbps112,
        _ => Bitrate::Kbps192,
    }
}

pub fn mp3(task: &Task, src: &Path, dest: &Path, quality: &str) -> Result<(), String> {
    let pcm = read_wav(src)?;
    let channels = pcm.channels.min(2) as u8;
    // More than two channels: keep the first two.
    let samples: Vec<i16> = if pcm.channels > 2 {
        pcm.samples.chunks_exact(pcm.channels as usize).flat_map(|f| [f[0], f[1]]).collect()
    } else {
        pcm.samples
    };
    let mut b = Builder::new().ok_or("MP3 isn't available")?;
    b.set_num_channels(channels).map_err(|e| format!("MP3: {e:?}"))?;
    b.set_sample_rate(pcm.rate).map_err(|e| format!("MP3: {e:?}"))?;
    b.set_brate(kbps(quality)).map_err(|e| format!("MP3: {e:?}"))?;
    b.set_quality(Quality::NearBest).map_err(|e| format!("MP3: {e:?}"))?;
    let mut enc = b.build().map_err(|e| format!("MP3: {e:?}"))?;
    let mut out = Vec::new();
    let step = 1152 * 64 * channels as usize;
    let total = samples.len().max(1);
    for (i, chunk) in samples.chunks(step).enumerate() {
        task.check()?;
        out.reserve(mp3lame_encoder::max_required_buffer_size(chunk.len()));
        let r = if channels == 2 { enc.encode_to_vec(InterleavedPcm(chunk), &mut out) } else { enc.encode_to_vec(MonoPcm(chunk), &mut out) };
        r.map_err(|e| format!("MP3: {e:?}"))?;
        task.report(((i + 1) * step).min(total) as f32 / total as f32);
    }
    out.reserve(7200);
    enc.flush_to_vec::<FlushNoGap>(&mut out).map_err(|e| format!("MP3: {e:?}"))?;
    std::fs::write(dest, out).map_err(|e| format!("Couldn't write the result: {e}"))
}

pub fn flac(task: &Task, src: &Path, dest: &Path) -> Result<(), String> {
    use flacenc::component::BitRepr;
    use flacenc::error::Verify;
    let pcm = read_wav(src)?;
    task.check()?;
    let samples: Vec<i32> = pcm.samples.iter().map(|&s| s as i32).collect();
    let config = flacenc::config::Encoder::default().into_verified().map_err(|_| "FLAC isn't available")?;
    let source = flacenc::source::MemSource::from_samples(&samples, pcm.channels as usize, 16, pcm.rate as usize);
    let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size).map_err(|e| format!("FLAC: {e:?}"))?;
    task.check()?;
    let mut sink = flacenc::bitsink::ByteSink::new();
    stream.write(&mut sink).map_err(|e| format!("FLAC: {e:?}"))?;
    std::fs::write(dest, sink.as_slice()).map_err(|e| format!("Couldn't write the result: {e}"))
}
