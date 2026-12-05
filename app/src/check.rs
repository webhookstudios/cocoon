//! `cocoon --self-check`: proves an installed copy can convert, without a window. Makes a
//! picture, a PDF and (with FFmpeg) a short clip in a temporary folder and converts each.

use std::path::PathBuf;
use std::sync::Arc;

use cocoon_core::formats::{Kind, Opt, target};
use cocoon_core::jobs::{Job, State};
use cocoon_core::settings::Options;
use cocoon_core::tools;

fn opts() -> Options {
    let mut o = Options::default();
    for x in Opt::ALL {
        o.set(x, x.default_value());
    }
    o
}

pub fn run(report: Option<PathBuf>) -> i32 {
    let dir = std::env::temp_dir().join(format!("cocoon-check-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut lines = vec![format!("Cocoon {}", cocoon_core::VERSION)];
    lines.push(format!("FFmpeg: {}", tools::ffmpeg().map(|p| p.display().to_string()).unwrap_or_else(|| "not found".into())));
    lines.push(format!("LibreOffice: {}", tools::soffice().map(|p| p.display().to_string()).unwrap_or_else(|| "not found".into())));
    let mut ok = true;

    let png = dir.join("check.png");
    let img = image::RgbaImage::from_fn(96, 64, |x, y| image::Rgba([x as u8 * 2, y as u8 * 3, 160, 255]));
    let _ = img.save(&png);
    let mut tries: Vec<(PathBuf, Kind, &str)> = vec![(png.clone(), Kind::Image, "jpg"), (png.clone(), Kind::Image, "webp"), (png.clone(), Kind::Image, "pdf")];
    if let Some(ff) = tools::ffmpeg() {
        let clip = dir.join("check.mkv");
        let made = tools::command(ff)
            .args(["-hide_banner", "-v", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=160x120:rate=10", "-f", "lavfi", "-i", "sine", "-t", "1", "-c:v", "ffv1", "-c:a", "flac", "-shortest"])
            .arg(&clip)
            .status()
            .is_ok_and(|s| s.success());
        if made {
            for t in ["mp4", "webm", "gif", "mp3", "m4a", "opus"] {
                tries.push((clip.clone(), Kind::Video, t));
            }
        } else {
            lines.push("FAIL FFmpeg couldn't make a test clip".into());
            ok = false;
        }
    } else {
        lines.push("FAIL FFmpeg wasn't found".into());
        ok = false;
    }
    let mut pdf_from = None;
    for (src, kind, key) in tries {
        let job = Arc::new(Job::new(src.clone(), kind, target(kind, key).unwrap(), opts(), Some(dir.clone()), dir.join("cache")));
        job.run();
        let st = job.status();
        if st.state == State::Done {
            lines.push(format!("ok   {} -> {key}", src.file_name().unwrap().to_string_lossy()));
            if key == "pdf" {
                pdf_from = st.outputs.first().cloned();
            }
        } else {
            lines.push(format!("FAIL {} -> {key}: {}", src.file_name().unwrap().to_string_lossy(), st.error));
            ok = false;
        }
    }
    if let Some(pdf) = pdf_from {
        let job = Arc::new(Job::new(pdf, Kind::Pdf, target(Kind::Pdf, "png").unwrap(), opts(), Some(dir.clone()), dir.join("cache")));
        job.run();
        let st = job.status();
        if st.state == State::Done {
            lines.push("ok   check.pdf -> png".into());
        } else {
            lines.push(format!("FAIL check.pdf -> png: {}", st.error));
            ok = false;
        }
    }
    lines.push(if ok { "All good".into() } else { "Something doesn't work".into() });
    let text = lines.join("\n");
    println!("{text}");
    if let Some(r) = report {
        let _ = std::fs::write(r, &text);
    }
    let _ = std::fs::remove_dir_all(&dir);
    if ok { 0 } else { 1 }
}
