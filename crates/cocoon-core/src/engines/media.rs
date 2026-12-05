//! Video and sound, with FFmpeg.
//!
//! The file is looked at first (streams, size, length), then FFmpeg is told exactly what to
//! make, with the best encoder this copy of FFmpeg has for each format. Animated GIFs get a
//! palette made from the clip itself, so colors stay steady.

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

use crate::formats::Opt;
use crate::jobs::{Ctl, Job, Res, fail};
use crate::tools;

pub struct Info {
    pub duration: f64,
    pub video: bool,
    pub audio: bool,
    pub width: u32,
    pub height: u32,
    /// Pixel shape: wider than tall pixels > 1.
    pub par: f64,
    pub fps: f64,
}

fn ratio(s: Option<&str>) -> f64 {
    let s = s.unwrap_or("");
    if let Some((a, b)) = s.split_once([':', '/']) {
        let (a, b) = (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0));
        if a > 0.0 && b > 0.0 {
            return a / b;
        }
    }
    0.0
}

pub fn probe(ctl: &Ctl, path: &Path) -> Res<Info> {
    let Some(probe) = tools::ffprobe() else {
        return fail("Videos and music need FFmpeg (its ffprobe tool wasn't found)");
    };
    let mut c = tools::command(probe);
    c.args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"]).arg(path);
    let text = tools::run(ctl, c, Duration::from_secs(60), |_| {}).map_err(|e| match e {
        crate::jobs::Fail::Failed(_) => crate::jobs::Fail::Failed("Couldn't read this file. It may be damaged, or not a video or song".into()),
        other => other,
    })?;
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let streams = v["streams"].as_array().cloned().unwrap_or_default();
    let is_picture = |s: &Value| s["disposition"]["attached_pic"].as_i64() == Some(1);
    let video = streams.iter().find(|s| s["codec_type"] == "video" && !is_picture(s));
    let audio = streams.iter().any(|s| s["codec_type"] == "audio");
    let num = |x: &Value| x.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| x.as_f64());
    let mut duration = num(&v["format"]["duration"]).unwrap_or(0.0);
    if duration <= 0.0 {
        duration = streams.iter().filter_map(|s| num(&s["duration"])).fold(0.0, f64::max);
    }
    let (mut width, mut height, mut par, mut fps) = (0, 0, 1.0, 0.0);
    if let Some(s) = video {
        width = s["width"].as_u64().unwrap_or(0) as u32;
        height = s["height"].as_u64().unwrap_or(0) as u32;
        par = ratio(s["sample_aspect_ratio"].as_str());
        if par <= 0.0 {
            par = 1.0;
        }
        fps = ratio(s["avg_frame_rate"].as_str());
        if !(1.0..=240.0).contains(&fps) {
            fps = ratio(s["r_frame_rate"].as_str());
        }
        // Rotated phone videos: the picture is shown turned, so swap the sides.
        let rotated = s["side_data_list"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| d["rotation"].as_f64())
            .chain(s["tags"]["rotate"].as_str().and_then(|r| r.parse().ok()))
            .any(|r: f64| (r.abs() - 90.0).abs() < 1.0 || (r.abs() - 270.0).abs() < 1.0);
        if rotated {
            std::mem::swap(&mut width, &mut height);
            par = 1.0 / par;
        }
    }
    Ok(Info { duration, video: video.is_some() && width > 0, audio, width, height, par, fps })
}

pub fn describe(path: &Path) -> String {
    let Ok(i) = probe(&Ctl::new(), path) else { return String::new() };
    let mut parts = Vec::new();
    if i.duration > 0.0 {
        let total = i.duration.round() as u64;
        let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
        parts.push(if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") });
    }
    if i.video {
        parts.push(format!("{}×{}", i.width, i.height));
    }
    parts.join(" · ")
}

/// The encoders this FFmpeg has.
fn encoders() -> &'static HashSet<String> {
    static E: OnceLock<HashSet<String>> = OnceLock::new();
    E.get_or_init(|| {
        let Some(ff) = tools::ffmpeg() else { return HashSet::new() };
        let mut c = tools::command(ff);
        c.args(["-hide_banner", "-encoders"]);
        let text = tools::run(&Ctl::new(), c, Duration::from_secs(30), |_| {}).unwrap_or_default();
        text.lines()
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                let flags = w.next()?;
                (flags.len() == 6 && (flags.starts_with('V') || flags.starts_with('A'))).then(|| w.next().map(str::to_string)).flatten()
            })
            .collect()
    })
}

fn has(name: &str) -> bool {
    encoders().contains(name)
}

fn pick(choices: &[&'static str], what: &str) -> Res<&'static str> {
    choices.iter().copied().find(|c| has(c)).ok_or_else(|| crate::jobs::Fail::Failed(format!("This copy of FFmpeg can't make {what}")))
}

const fn kbps(q: &str, high: u32, balanced: u32, small: u32) -> u32 {
    match q.as_bytes() {
        b"high" => high,
        b"small" => small,
        _ => balanced,
    }
}

fn even(n: f64) -> u32 {
    let n = n.round().max(2.0) as u32;
    n - n % 2
}

/// Output picture size: square pixels, at most `choice` lines tall.
fn out_size(info: &Info, choice: Option<u32>) -> (u32, u32) {
    let (mut w, mut h) = (info.width as f64 * info.par, info.height as f64);
    if let Some(c) = choice {
        if h > c as f64 {
            w = w * c as f64 / h;
            h = c as f64;
        }
    }
    (even(w), even(h))
}

/// Audio encoder arguments for one format.
fn audio_args(format: &str, q: &str) -> Res<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    Ok(match format {
        "mp3" => {
            pick(&["libmp3lame"], "MP3 sound")?;
            s(&["-c:a", "libmp3lame", "-b:a", &format!("{}k", kbps(q, 320, 192, 112)), "-id3v2_version", "3"])
        }
        "aac" => {
            let enc = pick(&["libfdk_aac", "aac", "aac_at", "aac_mf"], "AAC sound")?;
            s(&["-c:a", enc, "-b:a", &format!("{}k", kbps(q, 256, 192, 112))])
        }
        "opus" => {
            let enc = pick(&["libopus", "opus"], "Opus sound")?;
            let mut a = s(&["-c:a", enc, "-b:a", &format!("{}k", kbps(q, 192, 128, 80))]);
            if enc == "opus" {
                a.extend(s(&["-strict", "-2", "-ar", "48000"]));
            }
            a
        }
        "vorbis" => {
            let enc = pick(&["libvorbis", "vorbis"], "OGG sound")?;
            let mut a = s(&["-c:a", enc]);
            if enc == "libvorbis" {
                a.extend(s(&["-q:a", ["5", "7", "3"][["balanced", "high", "small"].iter().position(|x| *x == q).unwrap_or(0)]]));
            } else {
                a.extend(s(&["-strict", "-2", "-ac", "2"]));
            }
            a
        }
        "flac" => s(&["-c:a", "flac"]),
        "wav" => s(&["-c:a", "pcm_s16le"]),
        _ => return fail(format!("Unknown sound format {format}")),
    })
}

fn video_args(codec: &str, q: &str, w: u32, h: u32, fps: f64) -> Res<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let fps = if (1.0..=121.0).contains(&fps) { fps } else { 30.0 };
    let bits = (w as f64 * h as f64 * fps * match q {
        "high" => 0.12,
        "small" => 0.04,
        _ => 0.07,
    }) as u64;
    let rate = format!("{}k", (bits / 1000).max(200));
    Ok(match codec {
        "h264" => {
            let enc = pick(&["libx264", "h264_videotoolbox", "h264_mf", "libopenh264"], "H.264 video")?;
            let mut a = s(&["-c:v", enc]);
            match enc {
                "libx264" => a.extend(s(&["-crf", ["23", "19", "28"][["balanced", "high", "small"].iter().position(|x| *x == q).unwrap_or(0)], "-preset", "faster"])),
                "h264_mf" => a.extend(s(&["-b:v", &rate, "-rate_control", "quality"])),
                _ => a.extend(s(&["-b:v", &rate])),
            }
            a.extend(s(&["-pix_fmt", "yuv420p"]));
            a
        }
        "vp9" => {
            let enc = pick(&["libvpx-vp9", "libvpx"], "WebM video")?;
            let crf = ["33", "28", "40"][["balanced", "high", "small"].iter().position(|x| *x == q).unwrap_or(0)];
            let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(2, 16).to_string();
            let mut a = s(&["-c:v", enc, "-crf", crf, "-b:v", if enc == "libvpx" { &rate } else { "0" }, "-deadline", "good", "-cpu-used", "4", "-threads", &threads]);
            if enc == "libvpx-vp9" {
                a.extend(s(&["-row-mt", "1"]));
            }
            a.extend(s(&["-pix_fmt", "yuv420p"]));
            a
        }
        _ => return fail(format!("Unknown video format {codec}")),
    })
}

/// (container args, video codec, audio codec) for each output.
fn plan(key: &str) -> Option<(&'static [&'static str], Option<&'static str>, &'static str)> {
    Some(match key {
        "mp4" => (&["-f", "mp4", "-movflags", "+faststart"], Some("h264"), "aac"),
        "mov" => (&["-f", "mov", "-movflags", "+faststart"], Some("h264"), "aac"),
        "mkv" => (&["-f", "matroska"], Some("h264"), "opus"),
        "webm" => (&["-f", "webm"], Some("vp9"), "opus"),
        "mp3" => (&["-f", "mp3"], None, "mp3"),
        "m4a" => (&["-f", "ipod", "-movflags", "+faststart"], None, "aac"),
        "ogg" => (&["-f", "ogg"], None, "vorbis"),
        "opus" => (&["-f", "ogg"], None, "opus"),
        "flac" => (&["-f", "flac"], None, "flac"),
        "wav" => (&["-f", "wav"], None, "wav"),
        _ => return None,
    })
}

/// Runs FFmpeg, turning its progress lines into the job's progress.
fn run_ffmpeg(job: &Job, args: Vec<String>, duration: f64, scale: f32) -> Res {
    let Some(ff) = tools::ffmpeg() else { return fail("Videos and music need FFmpeg, which wasn't found") };
    let mut c = tools::command(ff);
    c.args(["-hide_banner", "-nostdin", "-y", "-v", "error", "-progress", "pipe:1", "-nostats"]);
    c.args(args);
    job.report(if duration > 0.0 { Some(0.0) } else { None });
    tools::run(&job.ctl, c, Duration::from_secs(6 * 3600), |line| {
        if duration > 0.0 {
            if let Some(us) = line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms=")) {
                if let Ok(us) = us.trim().parse::<f64>() {
                    job.report(Some(((us / 1e6 / duration) as f32 * scale).min(0.99 * scale)));
                }
            }
        }
    })?;
    Ok(())
}

pub fn convert(job: &Job) -> Res {
    let key = job.target.key;
    let info = probe(&job.ctl, &job.src)?;
    if key == "gif" {
        return to_gif(job, &info);
    }
    let Some((container, vcodec, acodec)) = plan(key) else { return fail(format!("Unknown format {key}")) };
    let q = job.opts.text(Opt::Quality);
    let want_video = vcodec.is_some() && info.video;
    let want_audio = info.audio && !(vcodec.is_some() && job.opts.text(Opt::Sound) == "remove");
    if vcodec.is_some() && !info.video {
        return fail("This file has no picture to put in a video. Pick a sound format instead.");
    }
    if vcodec.is_none() && !info.audio {
        return fail("This file has no sound to save.");
    }
    if !want_video && !want_audio {
        return fail("Nothing left to save once the sound is removed.");
    }
    let tmp = job.temp_dir()?.join(format!("out.{}", job.target.ext));
    let mut args: Vec<String> = vec!["-i".into(), job.src.to_string_lossy().into_owned(), "-map_metadata".into(), "0".into()];
    if want_video {
        let (w, h) = out_size(&info, job.opts.number(Opt::VideoSize));
        args.extend(["-map".into(), "0:V:0".into()]);
        args.extend(["-vf".into(), format!("scale={w}:{h}:flags=lanczos,setsar=1")]);
        args.extend(video_args(vcodec.unwrap(), &q, w, h, info.fps)?);
    } else {
        args.push("-vn".into());
    }
    if want_audio {
        args.extend(["-map".into(), "0:a:0".into()]);
        args.extend(audio_args(acodec, &q)?);
        // Opus and Vorbis can't carry more than 8 channels; MP3 not more than 2.
        if acodec == "mp3" {
            args.extend(["-ac".into(), "2".into()]);
        }
    } else {
        args.push("-an".into());
    }
    args.extend(["-sn".into(), "-dn".into()]);
    args.extend(container.iter().map(|s| s.to_string()));
    args.push(tmp.to_string_lossy().into_owned());
    run_ffmpeg(job, args, info.duration, 1.0)?;
    job.place(&tmp, None, None)?;
    Ok(())
}

fn to_gif(job: &Job, info: &Info) -> Res {
    if !info.video {
        return fail("This file has no picture to make a GIF from.");
    }
    if info.duration > 120.0 {
        return fail("GIFs get huge past a minute or two. Trim the video first, or pick a video format.");
    }
    let width = job.opts.number(Opt::GifSize).unwrap_or(480).min(even(info.width as f64 * info.par));
    let fps = job.opts.number(Opt::Fps).unwrap_or(12).clamp(1, 50);
    let tmp = job.temp_dir()?.join("out.gif");
    let filter = format!(
        "[0:V:0]fps={fps},scale={width}:-2:flags=lanczos,setsar=1,split[a][b];[a]palettegen=max_colors=256:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle[out]"
    );
    let args = vec![
        "-i".into(),
        job.src.to_string_lossy().into_owned(),
        "-filter_complex".into(),
        filter,
        "-map".into(),
        "[out]".into(),
        "-an".into(),
        "-loop".into(),
        "0".into(),
        "-f".into(),
        "gif".into(),
        tmp.to_string_lossy().into_owned(),
    ];
    run_ffmpeg(job, args, info.duration, 1.0)?;
    job.place(&tmp, None, None)?;
    Ok(())
}

/// The first picture of a file FFmpeg can read, as a PNG (for picture formats the picture
/// libraries don't read, such as HEIC).
pub fn decode_picture(ctl: &Ctl, src: &Path, out_png: &Path) -> Res {
    let Some(ff) = tools::ffmpeg() else { return fail("Reading this kind of picture needs FFmpeg, which wasn't found") };
    let mut c = tools::command(ff);
    c.args(["-hide_banner", "-nostdin", "-y", "-v", "error", "-i"]).arg(src);
    c.args(["-frames:v", "1", "-update", "1", "-pix_fmt", "rgba", "-f", "image2", "-c:v", "png"]).arg(out_png);
    tools::run(ctl, c, Duration::from_secs(300), |_| {})?;
    if !out_png.is_file() {
        return fail("Couldn't open this picture");
    }
    Ok(())
}
