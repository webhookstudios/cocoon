//! The bridge as the app uses it, on the PC.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

fn call(m: &str, a: Value) -> Value {
    let v: Value = serde_json::from_str(&cocoon_mobile::call(m, &a.to_string())).unwrap();
    if let Some(e) = v.get("err") {
        panic!("{m}: {e}");
    }
    v["ok"].clone()
}

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cocoon-mobile-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn png(path: &Path, w: u32, h: u32) {
    let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 90]));
    img.save(path).unwrap();
}

fn wait_batch(id: &Value) -> Value {
    let start = Instant::now();
    loop {
        let p = call("poll", json!({ "batch": id }));
        if p["finished"].as_bool() == Some(true) {
            return p;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "batch never finished");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_task(id: &str) -> Value {
    let start = Instant::now();
    loop {
        let t = call("task", json!({ "id": id }));
        if t["done"].as_bool() == Some(true) {
            return t;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "task never finished");
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn wav(path: &Path, rate: u32, channels: u16, seconds: f32) {
    let n = (rate as f32 * seconds) as usize;
    let mut data = Vec::new();
    for i in 0..n {
        let v = ((i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 12000.0) as i16;
        for _ in 0..channels {
            data.extend_from_slice(&v.to_le_bytes());
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    std::fs::write(path, out).unwrap();
}

#[test]
fn pictures_shrink_and_join_into_one_pdf() {
    let d = dir("pics");
    let (a, b) = (d.join("beach.png"), d.join("hills.png"));
    png(&a, 1600, 1000);
    png(&b, 800, 600);
    let out = d.join("out");
    let id = call("start", json!({
        "cache": d.join("cache"), "outdir": out,
        "groups": [
            { "kind": "image", "target": "jpg", "opts": { "quality": "small", "image_size": "800" }, "files": [{ "id": "1", "path": a }] },
            { "kind": "image", "target": "pdf", "opts": { "combine": true, "image_size": "original" }, "files": [{ "id": "2", "path": a }, { "id": "3", "path": b }] },
        ],
    }));
    let p = wait_batch(&id);
    let job = &p["jobs"]["1"];
    assert_eq!(job["state"], "done", "{job}");
    let jpg = job["outputs"][0].as_str().unwrap();
    let small = image::open(jpg).unwrap();
    assert!(small.width() <= 800 && small.width() < 1600);
    assert_eq!(p["combines"][0]["ok"].as_str().map(|s| s.ends_with(".pdf")), Some(true), "{p}");
    let pdf = std::fs::read(p["combines"][0]["ok"].as_str().unwrap()).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn a_broken_picture_fails_with_words_not_a_crash() {
    let d = dir("broken");
    let bad = d.join("bad.png");
    std::fs::write(&bad, b"not a picture").unwrap();
    let id = call("start", json!({ "cache": d.join("c"), "outdir": d.join("o"),
        "groups": [{ "kind": "image", "target": "webp", "opts": {}, "files": [{ "id": "x", "path": bad }] }] }));
    let p = wait_batch(&id);
    assert_eq!(p["jobs"]["x"]["state"], "failed");
    assert!(!p["jobs"]["x"]["error"].as_str().unwrap().is_empty());
}

#[test]
fn sound_becomes_mp3_and_flac() {
    let d = dir("sound");
    let src = d.join("tone.wav");
    wav(&src, 44100, 2, 2.0);
    let wav_len = std::fs::metadata(&src).unwrap().len();
    for (what, ext) in [("mp3", "mp3"), ("flac", "flac")] {
        let out = d.join(format!("tone.{ext}"));
        call("encode", json!({ "id": what, "what": what, "src": src, "out": out, "quality": "balanced" }));
        let t = wait_task(what);
        assert!(t.get("error").is_none(), "{t}");
        let bytes = std::fs::read(&out).unwrap();
        assert!((bytes.len() as u64) < wav_len, "{what} should be smaller than the WAV");
        if what == "flac" { assert!(bytes.starts_with(b"fLaC")) } else { assert!(bytes[0] == 0xFF || bytes.starts_with(b"ID3")) }
    }
}

#[test]
fn smaller_mp3_setting_makes_a_smaller_file() {
    let d = dir("mp3q");
    let src = d.join("tone.wav");
    wav(&src, 48000, 1, 3.0);
    let mut sizes = vec![];
    for q in ["high", "small"] {
        let out = d.join(format!("{q}.mp3"));
        call("encode", json!({ "id": format!("q{q}"), "what": "mp3", "src": src, "out": out, "quality": q }));
        wait_task(&format!("q{q}"));
        sizes.push(std::fs::metadata(&out).unwrap().len());
    }
    assert!(sizes[1] < sizes[0]);
}

#[test]
fn frames_become_an_animated_gif() {
    let d = dir("gif");
    let frames = d.join("frames");
    std::fs::create_dir_all(&frames).unwrap();
    for i in 0..5 {
        png(&frames.join(format!("{i:05}.png")), 64 + i, 48);
    }
    let out = d.join("clip.gif");
    call("encode", json!({ "id": "g", "what": "gif", "src": frames, "out": out, "fps": 10 }));
    let t = wait_task("g");
    assert!(t.get("error").is_none(), "{t}");
    assert!(std::fs::read(&out).unwrap().starts_with(b"GIF8"));
}

#[test]
fn phone_lists_say_what_needs_a_computer() {
    let v = call("targets", json!({ "kind": "video", "ext": "mov" }));
    let t = v["targets"].as_array().unwrap();
    let get = |k: &str| t.iter().find(|x| x["key"] == k).unwrap().clone();
    assert_eq!(get("mp4")["phone"], true);
    assert_eq!(get("webm")["phone"], false);
    assert!(!get("webm")["why"].as_str().unwrap().is_empty());
    let jpg = call("targets", json!({ "kind": "image", "ext": "jpeg" }));
    assert_eq!(jpg["default"], "jpg", "a photo defaults to a (smaller) JPEG");
    assert_eq!(call("targets", json!({ "kind": "video", "ext": "mp4" }))["default"], "mp4", "a video defaults to a smaller MP4");
    assert_eq!(call("targets", json!({ "kind": "audio", "ext": "mp3" }))["default"], "m4a");
    assert_eq!(call("targets", json!({ "kind": "audio", "ext": "ogg" }))["default"], "mp3");
    let docs = call("targets", json!({ "kind": "document", "ext": "docx" }));
    let d = docs["targets"].as_array().unwrap();
    assert!(d.iter().any(|x| x["key"] == "txt" && x["phone"] == true));
    assert!(d.iter().any(|x| x["key"] == "pdf" && x["phone"] == false));
}
