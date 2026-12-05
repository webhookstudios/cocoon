//! Picks the engine for a job and runs it.

pub mod image;
pub mod media;
pub mod office;
pub mod pdf;
pub mod sheet;

use std::path::Path;

use crate::formats::Kind;
use crate::jobs::{Job, Res};
use crate::tools;

pub fn convert(job: &Job) -> Res {
    match job.kind {
        Kind::Video | Kind::Audio => media::convert(job),
        Kind::Image => image::convert(job),
        Kind::Pdf => pdf::convert(job),
        Kind::Document | Kind::Presentation | Kind::Spreadsheet => office::convert(job),
    }
}

/// A short line about the file for the list ("1:05 · 1920×1080"), or "".
pub fn describe(kind: Kind, path: &Path) -> String {
    match kind {
        Kind::Video | Kind::Audio => media::describe(path),
        Kind::Image => image::describe(path),
        Kind::Pdf => pdf::describe(path),
        _ => String::new(),
    }
}

/// Plain words about what this computer can't do, for About and the file rows.
pub fn missing() -> Vec<&'static str> {
    let mut out = Vec::new();
    if tools::ffmpeg().is_none() {
        out.push("Videos and music need FFmpeg, which wasn't found.");
    }
    if tools::soffice().is_none() {
        out.push("Most documents, slides and spreadsheets need LibreOffice.");
    }
    out
}

/// Why this kind of file can't be converted to `target` here, before trying. None if it can.
pub fn blocked(kind: Kind, target: &str, path: &Path) -> Option<&'static str> {
    match kind {
        Kind::Video | Kind::Audio if tools::ffmpeg().is_none() => Some("Needs FFmpeg, which wasn't found"),
        Kind::Document | Kind::Presentation | Kind::Spreadsheet if tools::soffice().is_none() && !office::native(kind, target, path) => {
            Some("Needs LibreOffice")
        }
        Kind::Pdf if matches!(target, "docx" | "odt") && tools::soffice().is_none() => Some("Needs LibreOffice"),
        _ => None,
    }
}
