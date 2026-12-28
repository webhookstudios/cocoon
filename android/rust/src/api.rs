//! The methods Android can call, by name.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use cocoon_core::engines;
use cocoon_core::formats::{self, Choices, Kind, ORDER, Opt, Target};
use cocoon_core::jobs::{Batch, Combine, Job, State};
use cocoon_core::settings::Options;
use serde_json::{Value, json};

use crate::{audio, gif, tasks};

type Answer = Result<Value, String>;

const THEMES: &str = include_str!("../../../crates/sedge-kit/assets/themes.json");

fn s<'a>(a: &'a Value, k: &str) -> &'a str {
    a[k].as_str().unwrap_or("")
}

fn kind_arg(a: &Value) -> Result<Kind, String> {
    Kind::from_key(s(a, "kind")).ok_or_else(|| format!("Unknown kind {}", s(a, "kind")))
}

/// What the phone does itself (with Android's own encoders); everything else in the media
/// lists is desktop only for now.
const PHONE_MEDIA: &[&str] = &["mp4", "gif", "mp3", "m4a", "flac", "wav"];
const DESKTOP_ONLY: &str = "Only in Cocoon on a computer for now";

/// None if the phone can make this; otherwise why not, in a few words.
pub fn phone_blocked(kind: Kind, target: &str, ext: &str) -> Option<&'static str> {
    match kind {
        Kind::Video | Kind::Audio => (!PHONE_MEDIA.contains(&target)).then_some(DESKTOP_ONLY),
        Kind::Image => None,
        Kind::Pdf => matches!(target, "docx" | "odt").then_some(DESKTOP_ONLY),
        Kind::Document | Kind::Spreadsheet => {
            let probe = PathBuf::from(format!("file.{ext}"));
            (!engines::office::native(kind, target, &probe)).then_some(DESKTOP_ONLY)
        }
        Kind::Presentation => Some(DESKTOP_ONLY),
    }
}

fn opt_json(o: Opt) -> Value {
    let (form, choices) = match o.choices() {
        Choices::List(l) => ("list", l.iter().map(|(v, l)| json!([v, l])).collect::<Vec<_>>()),
        Choices::Text => ("text", vec![]),
        Choices::Switch => ("switch", vec![]),
    };
    json!({ "key": o.key(), "label": o.label(), "form": form, "choices": choices, "default": o.default_value() })
}

fn target_json(kind: Kind, t: &Target, ext: &str) -> Value {
    let why = phone_blocked(kind, t.key, ext);
    json!({
        "key": t.key, "label": t.label, "ext": t.ext, "many": t.many,
        "options": t.options.iter().map(|&o| opt_json(o)).collect::<Vec<_>>(),
        "phone": why.is_none(), "why": why.unwrap_or(""),
    })
}

struct Running {
    batch: Batch,
    ids: Vec<String>,
}

static BATCHES: LazyLock<Mutex<HashMap<String, Running>>> = LazyLock::new(Default::default);
static NEXT: AtomicUsize = AtomicUsize::new(1);

fn state_key(s: State) -> &'static str {
    match s {
        State::Waiting => "waiting",
        State::Running => "running",
        State::Done => "done",
        State::Failed => "failed",
        State::Cancelled => "cancelled",
    }
}

fn paths(v: &[PathBuf]) -> Vec<String> {
    v.iter().map(|p| p.to_string_lossy().into_owned()).collect()
}

pub fn run(method: &str, a: &Value) -> Answer {
    Ok(match method {
        "themes" => serde_json::from_str(THEMES).map_err(|e| e.to_string())?,

        // ---- what a file is and what it can become ----
        "inspect" => {
            let path = Path::new(s(a, "path"));
            let kind = formats::kind_of(path);
            let describe = match kind {
                Some(k @ (Kind::Image | Kind::Pdf)) => engines::describe(k, path),
                _ => String::new(),
            };
            json!({ "kind": kind.map(Kind::key), "describe": describe })
        }
        "targets" => {
            let kind = kind_arg(a)?;
            let ext = s(a, "ext").to_lowercase();
            let def = formats::default_target(kind, Some(Path::new(&format!("file.{ext}"))));
            let list: Vec<Value> = formats::targets_for(kind).iter().map(|t| target_json(kind, t, &ext)).collect();
            // What people on a phone want most: a smaller MP4, an MP3, a JPEG. Making the same
            // format again is useful for these (it shrinks the file). Otherwise the first one the
            // phone can make that isn't the file's own format.
            let favorite = match kind {
                Kind::Video => Some("mp4"),
                Kind::Audio => Some(if ext == "mp3" { "m4a" } else { "mp3" }),
                Kind::Image => Some("jpg"),
                _ => None,
            };
            let preferred = favorite
                .filter(|f| formats::targets_for(kind).iter().any(|t| t.key == *f))
                .or_else(|| {
                    formats::targets_for(kind)
                        .iter()
                        .find(|t| phone_blocked(kind, t.key, &ext).is_none() && t.key != ext && !(t.key == "jpg" && matches!(ext.as_str(), "jpeg" | "jpe" | "jfif")))
                        .map(|t| t.key)
                })
                .unwrap_or(def.key);
            json!({ "title": kind.title(), "targets": list, "default": preferred })
        }
        "kinds" => {
            let all: Vec<Value> = ORDER
                .iter()
                .map(|&k| {
                    let (mut here, mut desktop) = (vec![], vec![]);
                    for t in formats::targets_for(k) {
                        // For documents and sheets the answer depends on the file; ask for a common one.
                        let ext = match k {
                            Kind::Document => "docx",
                            Kind::Spreadsheet => "xlsx",
                            _ => "",
                        };
                        if phone_blocked(k, t.key, ext).is_none() { here.push(t.label) } else { desktop.push(t.label) }
                    }
                    json!({ "kind": k.key(), "title": k.title(), "phone": here, "desktop": desktop })
                })
                .collect();
            json!(all)
        }

        // ---- converting with the shared engines (pictures, PDFs, some documents) ----
        "start" => {
            let cache = PathBuf::from(s(a, "cache"));
            let outdir = PathBuf::from(s(a, "outdir"));
            std::fs::create_dir_all(&outdir).map_err(|e| format!("Couldn't make the results folder: {e}"))?;
            let (mut jobs, mut combines, mut ids) = (vec![], vec![], vec![]);
            for g in a["groups"].as_array().into_iter().flatten() {
                let kind = kind_arg(g)?;
                let target = formats::target(kind, s(g, "target")).ok_or("Unknown format")?;
                let opts = Options(g["opts"].as_object().map(|m| m.clone().into_iter().collect()).unwrap_or_default());
                let combine = target.key == "merge" || (target.options.contains(&Opt::Combine) && opts.on(Opt::Combine));
                let files: Vec<&Value> = g["files"].as_array().into_iter().flatten().collect();
                let stage = if combine && files.len() > 1 { Combine::make_stage(&cache).ok() } else { None };
                let mut group = vec![];
                for f in files {
                    let mut job = Job::new(PathBuf::from(s(f, "path")), kind, target, opts.clone(), Some(outdir.clone()), cache.clone());
                    job.stage_dir = stage.clone();
                    let job = Arc::new(job);
                    ids.push(s(f, "id").to_string());
                    group.push(job);
                }
                if let Some(stage) = stage {
                    combines.push(Arc::new(Combine::new(group.clone(), outdir.clone(), kind.combined_stem().to_string(), stage)));
                }
                jobs.extend(group);
            }
            if jobs.is_empty() {
                return Err("Nothing to convert".into());
            }
            let id = format!("b{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let batch = Batch::start(jobs, combines, 2, Arc::new(|| {}));
            BATCHES.lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), Running { batch, ids });
            json!(id)
        }
        "poll" => {
            let all = BATCHES.lock().unwrap_or_else(|e| e.into_inner());
            let r = all.get(s(a, "batch")).ok_or("That conversion is gone")?;
            let mut jobs = serde_json::Map::new();
            for (id, job) in r.ids.iter().zip(&r.batch.jobs) {
                let st = job.status();
                jobs.insert(
                    id.clone(),
                    json!({
                        "state": state_key(st.state), "progress": st.progress, "outputs": paths(&st.outputs),
                        "extras": paths(&st.extras), "error": st.error, "note": st.note,
                    }),
                );
            }
            let combines: Vec<Value> = r
                .batch
                .combines
                .iter()
                .map(|c| match c.result() {
                    Some(Ok(p)) => json!({ "ok": p.to_string_lossy() }),
                    Some(Err(e)) => json!({ "err": e }),
                    None => Value::Null,
                })
                .collect();
            json!({ "finished": r.batch.finished(), "jobs": jobs, "combines": combines })
        }
        "cancel" => {
            if let Some(r) = BATCHES.lock().unwrap_or_else(|e| e.into_inner()).get(s(a, "batch")) {
                r.batch.cancel();
            }
            Value::Null
        }
        "forget" => {
            BATCHES.lock().unwrap_or_else(|e| e.into_inner()).remove(s(a, "batch"));
            Value::Null
        }

        // ---- sound and GIFs from what the phone decoded ----
        "encode" => {
            let (id, what) = (s(a, "id").to_string(), s(a, "what").to_string());
            let (src, dest) = (PathBuf::from(s(a, "src")), PathBuf::from(s(a, "out")));
            let quality = s(a, "quality").to_string();
            let fps = a["fps"].as_u64().unwrap_or(12) as u32;
            if !matches!(what.as_str(), "mp3" | "flac" | "gif") {
                return Err(format!("Unknown encoder {what}"));
            }
            tasks::spawn(&id, move |t| {
                let r = match what.as_str() {
                    "mp3" => audio::mp3(t, &src, &dest, &quality),
                    "flac" => audio::flac(t, &src, &dest),
                    _ => gif::from_frames(t, &src, &dest, fps),
                };
                if r.is_err() {
                    let _ = std::fs::remove_file(&dest);
                }
                r
            });
            Value::Null
        }
        "task" => {
            let t = tasks::get(s(a, "id")).ok_or("That job is gone")?;
            match t.end() {
                None => json!({ "done": false, "progress": t.progress() }),
                Some(Ok(())) => json!({ "done": true, "progress": 1.0 }),
                Some(Err(e)) if e == tasks::STOPPED => json!({ "done": true, "stopped": true }),
                Some(Err(e)) => json!({ "done": true, "error": e }),
            }
        }
        "task_cancel" => {
            if let Some(t) = tasks::get(s(a, "id")) {
                t.stop();
            }
            Value::Null
        }
        "task_forget" => {
            tasks::forget(s(a, "id"));
            Value::Null
        }
        _ => return Err(format!("Unknown method {method}")),
    })
}
