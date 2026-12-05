//! PDFs, in Rust: hayro draws pages as pictures, lopdf reads the text, joins files and makes
//! them smaller. DOCX and ODT go through LibreOffice.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use lopdf::{Dictionary, Document, Object, ObjectId};

use crate::formats::{Kind, Opt, parse_pages};
use crate::jobs::{Fail, Job, Res, fail, unique_path};

fn read_pdf(path: &Path) -> Res<hayro::hayro_syntax::Pdf> {
    let data = std::fs::read(path)?;
    hayro::hayro_syntax::Pdf::new(data).map_err(|e| match e {
        hayro::hayro_syntax::LoadPdfError::Decryption(_) => Fail::Failed("This PDF is locked with a password. Unlock it first.".into()),
        _ => Fail::Failed("Couldn't read this PDF. It may be damaged.".into()),
    })
}

pub fn page_count(path: &Path) -> Res<usize> {
    Ok(read_pdf(path)?.pages().len())
}

pub fn describe(path: &Path) -> String {
    match page_count(path) {
        Ok(1) => "1 page".into(),
        Ok(n) => format!("{n} pages"),
        Err(_) => String::new(),
    }
}

/// Each chosen page as a picture. One page -> one file beside the source; more -> a folder.
/// `start` is where the progress bar begins (after an earlier step).
pub fn pages_to_images(job: &Job, path: &Path, key: &str, dpi: f32, pages_text: &str, start: f32) -> Res {
    let pdf = read_pdf(path)?;
    let pages = pdf.pages();
    let chosen = parse_pages(pages_text, pages.len()).map_err(Fail::Failed)?;
    let stem = job.stem();
    let base = job.stage_dir.clone().unwrap_or_else(|| job.out_folder());
    let folder = if chosen.len() > 1 {
        let f = unique_path(&base, &stem, "");
        std::fs::create_dir_all(&f)?;
        job.add_output(f.clone());
        Some(f)
    } else {
        None
    };
    let width = chosen.iter().max().unwrap_or(&1).to_string().len();
    let word = if job.kind == Kind::Pdf { "page" } else { "slide" };
    let cache = hayro::RenderCache::new();
    let settings = hayro::hayro_interpret::InterpreterSettings::default();
    let render = hayro::RenderSettings::default();
    let scale = dpi / 72.0;
    for (i, n) in chosen.iter().enumerate() {
        job.check()?;
        let page = &pages[n - 1];
        let (w, h) = page.render_dimensions();
        if w * scale > 16000.0 || h * scale > 16000.0 {
            return fail(format!("Page {n} is too big to make a picture of at this detail. Pick less detail."));
        }
        let pix = hayro::render(page, &cache, &settings, &render, &hayro::PixmapSettings { x_scale: scale, y_scale: scale, bg_color: hayro::vello_cpu::color::palette::css::WHITE });
        let (pw, ph) = (pix.width() as u32, pix.height() as u32);
        let rgb: Vec<u8> = pix.data().iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        let img = image::RgbImage::from_raw(pw, ph, rgb).ok_or_else(|| Fail::Failed("Couldn't draw this page".into()))?;
        let dest = match &folder {
            Some(f) => f.join(format!("{stem} {word} {n:0width$}.{key}")),
            None => unique_path(&base, &stem, key),
        };
        let tmp = job.temp_dir()?.join(format!("p.{key}"));
        if key == "png" {
            img.save_with_format(&tmp, image::ImageFormat::Png).map_err(|e| Fail::Failed(e.to_string()))?;
        } else {
            std::fs::write(&tmp, super::image::jpeg_bytes(&img, 90)?)?;
        }
        crate::jobs::move_file(&tmp, &dest)?;
        if folder.is_none() {
            job.add_output(dest);
        }
        job.report(Some(start + (1.0 - start) * (i + 1) as f32 / chosen.len() as f32));
    }
    Ok(())
}

fn load(path: &Path) -> Res<Document> {
    let doc = Document::load(path).map_err(|_| Fail::Failed("Couldn't read this PDF. It may be damaged.".into()))?;
    if doc.is_encrypted() {
        return fail("This PDF is locked with a password. Unlock it first.");
    }
    Ok(doc)
}

fn page_texts(job: &Job, path: &Path) -> Res<Vec<(usize, String)>> {
    let doc = load(path)?;
    let count = doc.get_pages().len();
    let chosen = parse_pages(&job.opts.text(Opt::Pages), count).map_err(Fail::Failed)?;
    let mut out = Vec::new();
    for (i, n) in chosen.iter().enumerate() {
        job.check()?;
        let text = doc.extract_text(&[*n as u32]).unwrap_or_default();
        out.push((*n, text));
        job.report(Some(0.9 * (i + 1) as f32 / chosen.len() as f32));
    }
    Ok(out)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn convert(job: &Job) -> Res {
    let key = job.target.key;
    let src = job.src.clone();
    match key {
        "png" | "jpg" => {
            let dpi = job.opts.number(Opt::Dpi).unwrap_or(150) as f32;
            pages_to_images(job, &src, key, dpi, &job.opts.text(Opt::Pages), 0.0)?;
        }
        "txt" => {
            let pages = page_texts(job, &src)?;
            let mut text = String::new();
            for (_, t) in &pages {
                text.push_str(t.trim_end());
                text.push_str("\n\n\u{c}");
            }
            if pages.iter().all(|(_, t)| t.trim().is_empty()) {
                return fail("This PDF has no text to take out; its pages may be scanned pictures.");
            }
            let tmp = job.temp_dir()?.join("out.txt");
            std::fs::write(&tmp, text.trim_end_matches('\u{c}'))?;
            job.place(&tmp, None, None)?;
        }
        "html" => {
            let pages = page_texts(job, &src)?;
            let title = escape(&job.stem());
            let mut html = format!(
                "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<style>body{{font-family:sans-serif;max-width:46em;margin:2em auto;padding:0 1em;line-height:1.5}}section{{border-bottom:1px solid #ccc;padding-bottom:1em;margin-bottom:1em}}h2{{font-size:.9em;color:#777}}</style>\n</head>\n<body>\n"
            );
            for (n, t) in &pages {
                let _ = writeln!(html, "<section id=\"page-{n}\">\n<h2>Page {n}</h2>");
                for para in t.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
                    let _ = writeln!(html, "<p>{}</p>", escape(para).replace('\n', "<br>\n"));
                }
                html.push_str("</section>\n");
            }
            html.push_str("</body>\n</html>\n");
            let tmp = job.temp_dir()?.join("out.html");
            std::fs::write(&tmp, html)?;
            job.place(&tmp, None, None)?;
        }
        "docx" | "odt" => return super::office::convert(job),
        "small" => {
            job.report(None);
            let q = job.opts.text(Opt::Quality);
            let tmp = job.temp_dir()?.join("out.pdf");
            shrink(job, &src, &tmp, &q)?;
            let (old, new) = (std::fs::metadata(&src)?.len(), std::fs::metadata(&tmp)?.len());
            if new >= old {
                std::fs::copy(&src, &tmp)?;
                job.note("Already as small as it gets; saved a copy");
            }
            job.place(&tmp, None, Some(&format!("{} (smaller)", job.stem())))?;
        }
        "merge" => {
            // Each file is just handed on; the group joins them afterwards.
            let tmp = job.temp_dir()?.join("out.pdf");
            load(&src)?;
            std::fs::copy(&src, &tmp)?;
            job.place(&tmp, None, None)?;
        }
        _ => return fail(format!("Unknown PDF output {key}")),
    }
    job.report(Some(1.0));
    Ok(())
}

/// Recompresses the pictures inside a PDF (smaller and, past a size, scaled down), then
/// squeezes everything else and drops what nothing uses.
fn shrink(job: &Job, src: &Path, dest: &Path, quality: &str) -> Res {
    let (max_side, q) = match quality {
        "high" => (2600, 85),
        "small" => (1100, 55),
        _ => (1700, 72),
    };
    let mut doc = load(src)?;
    let ids: Vec<ObjectId> = doc.objects.keys().copied().collect();
    for id in ids {
        job.check()?;
        let Some(Object::Stream(stream)) = doc.objects.get(&id) else { continue };
        let d = &stream.dict;
        if d.get(b"Subtype").and_then(Object::as_name).ok() != Some(b"Image".as_slice()) {
            continue;
        }
        if d.has(b"ImageMask") || d.has(b"Mask") || d.has(b"Decode") || d.get(b"BitsPerComponent").and_then(Object::as_i64).ok() != Some(8) {
            continue;
        }
        let filters: Vec<Vec<u8>> = match d.get(b"Filter") {
            Ok(Object::Name(n)) => vec![n.clone()],
            Ok(Object::Array(a)) => a.iter().filter_map(|o| o.as_name().ok().map(<[u8]>::to_vec)).collect(),
            _ => vec![],
        };
        let channels = match d.get(b"ColorSpace") {
            Ok(Object::Name(n)) if n == b"DeviceRGB" => 3,
            Ok(Object::Name(n)) if n == b"DeviceGray" => 1,
            Ok(Object::Array(a)) if a.first().and_then(|o| o.as_name().ok()) == Some(b"ICCBased".as_slice()) => {
                let n = a.get(1).and_then(|r| r.as_reference().ok()).and_then(|r| doc.get_object(r).ok()).and_then(|o| o.as_stream().ok()).and_then(|s| s.dict.get(b"N").and_then(Object::as_i64).ok());
                match n {
                    Some(3) => 3,
                    Some(1) => 1,
                    _ => continue,
                }
            }
            _ => continue,
        };
        let (w, h) = (d.get(b"Width").and_then(Object::as_i64).unwrap_or(0) as u32, d.get(b"Height").and_then(Object::as_i64).unwrap_or(0) as u32);
        if w < 16 || h < 16 {
            continue;
        }
        let img = if filters == [b"DCTDecode".to_vec()] {
            match image::load_from_memory_with_format(&stream.content, image::ImageFormat::Jpeg) {
                Ok(i) => i,
                Err(_) => continue,
            }
        } else if filters.iter().all(|f| f == b"FlateDecode") && !filters.is_empty() && !d.has(b"DecodeParms") {
            let Ok(raw) = stream.decompressed_content() else { continue };
            if raw.len() < (w * h * channels) as usize {
                continue;
            }
            let raw = raw[..(w * h * channels) as usize].to_vec();
            match channels {
                3 => image::RgbImage::from_raw(w, h, raw).map(image::DynamicImage::ImageRgb8),
                _ => image::GrayImage::from_raw(w, h, raw).map(image::DynamicImage::ImageLuma8),
            }
            .unwrap_or_default()
        } else {
            continue;
        };
        if img.width() == 0 {
            continue;
        }
        let img = if img.width().max(img.height()) > max_side { img.resize(max_side, max_side, image::imageops::FilterType::Lanczos3) } else { img };
        let mut buf = Vec::new();
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, q);
        let gray = channels == 1;
        let ok = if gray { img.to_luma8().write_with_encoder(enc) } else { img.to_rgb8().write_with_encoder(enc) };
        if ok.is_err() || buf.len() >= stream.content.len() {
            continue;
        }
        let Some(Object::Stream(s)) = doc.objects.get_mut(&id) else { continue };
        s.dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
        s.dict.remove(b"DecodeParms");
        s.dict.set("Width", img.width() as i64);
        s.dict.set("Height", img.height() as i64);
        s.dict.set("ColorSpace", Object::Name(if gray { b"DeviceGray".to_vec() } else { b"DeviceRGB".to_vec() }));
        s.dict.set("BitsPerComponent", 8);
        s.set_content(buf);
        s.allows_compression = false;
    }
    doc.prune_objects();
    doc.delete_zero_length_streams();
    doc.compress();
    let mut file = std::io::BufWriter::new(std::fs::File::create(dest)?);
    doc.save_to(&mut file).map_err(|e| Fail::Failed(format!("Couldn't save the smaller PDF: {e}")))?;
    Ok(())
}

fn inherited(doc: &Document, page: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current = page;
    let mut seen = HashSet::new();
    while seen.insert(current) {
        let node = doc.get_dictionary(current).ok()?;
        if let Ok(v) = node.get(key) {
            return Some(v.clone());
        }
        current = node.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

/// Joins PDFs into one, in the order given.
pub fn unite(parts: &[PathBuf], dest: &Path) -> Result<(), String> {
    let mut out = Document::with_version("1.7");
    let pages_id = out.new_object_id();
    let mut kids = Vec::new();
    let mut next = out.max_id + 1;
    for part in parts {
        let mut doc = Document::load(part).map_err(|_| format!("Couldn't read {}", part.display()))?;
        if doc.is_encrypted() {
            return Err(format!("{} is locked with a password", part.file_name().unwrap_or_default().to_string_lossy()));
        }
        // Pages may take their size and resources from the tree above them; copy those in.
        for page in doc.get_pages().into_values() {
            let mut d: Dictionary = doc.get_dictionary(page).map_err(|e| e.to_string())?.clone();
            for key in ["MediaBox", "CropBox", "Resources", "Rotate"] {
                if !d.has(key.as_bytes()) {
                    if let Some(v) = inherited(&doc, page, key.as_bytes()) {
                        d.set(key, v);
                    }
                }
            }
            if !d.has(b"Resources") {
                d.set("Resources", Dictionary::new());
            }
            doc.objects.insert(page, Object::Dictionary(d));
        }
        doc.renumber_objects_with(next);
        next = doc.max_id + 1;
        let pages: Vec<ObjectId> = doc.get_pages().into_values().collect();
        let page_set: HashSet<ObjectId> = pages.iter().copied().collect();
        for (id, obj) in doc.objects {
            let kind = obj.type_name().unwrap_or(b"").to_vec();
            if page_set.contains(&id) {
                let mut d = obj.as_dict().map_err(|e| e.to_string())?.clone();
                d.set("Parent", pages_id);
                out.objects.insert(id, Object::Dictionary(d));
            } else if !matches!(kind.as_slice(), b"Catalog" | b"Pages" | b"Outlines" | b"Outline") {
                out.objects.insert(id, obj);
            }
        }
        kids.extend(pages);
    }
    out.max_id = next;
    let count = kids.len() as i64;
    out.objects.insert(
        pages_id,
        Object::Dictionary(lopdf::dictionary! { "Type" => "Pages", "Kids" => kids.into_iter().map(Object::Reference).collect::<Vec<_>>(), "Count" => count }),
    );
    let catalog = out.add_object(lopdf::dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    out.trailer.set("Root", catalog);
    out.prune_objects();
    out.compress();
    let mut file = std::io::BufWriter::new(std::fs::File::create(dest).map_err(|e| e.to_string())?);
    out.save_to(&mut file).map_err(|e| format!("Couldn't save the joined PDF: {e}"))
}
