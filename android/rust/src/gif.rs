//! An animated GIF from frames the phone took out of a video (PNG files, in order).

use std::path::Path;

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame};

use crate::tasks::Task;

pub fn from_frames(task: &Task, dir: &Path, dest: &Path, fps: u32) -> Result<(), String> {
    let mut frames: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("Couldn't read the frames: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .collect();
    frames.sort();
    if frames.is_empty() {
        return Err("No frames came out of the video".into());
    }
    let file = std::fs::File::create(dest).map_err(|e| format!("Couldn't write the result: {e}"))?;
    let mut enc = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
    enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
    let delay = Delay::from_numer_denom_ms(1000, fps.clamp(1, 50));
    let n = frames.len();
    for (i, f) in frames.iter().enumerate() {
        task.check()?;
        let img = image::open(f).map_err(|e| format!("A frame couldn't be read: {e}"))?.to_rgba8();
        enc.encode_frame(Frame::from_parts(img, 0, 0, delay)).map_err(|e| e.to_string())?;
        task.report((i + 1) as f32 / n as f32);
    }
    Ok(())
}
