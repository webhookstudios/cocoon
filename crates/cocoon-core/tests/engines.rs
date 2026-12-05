//! Makes one small file of every kind, converts each to every format it offers, and checks
//! each result is a real file of the right type. Parts that need FFmpeg or LibreOffice are
//! skipped (and said so) when those aren't installed.
//!
//!   cargo test -p cocoon-core --test engines -- --nocapture
//!   COCOON_KEEP=/some/folder   keeps the samples and results there

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use cocoon_core::formats::{Kind, Opt, targets_for};
use cocoon_core::jobs::{Batch, Combine, Job, State};
use cocoon_core::settings::Options;
use cocoon_core::tools;

fn ffmpeg(args: &[&str]) -> bool {
    let Some(ff) = tools::ffmpeg() else { return false };
    Command::new(ff).args(["-hide_banner", "-v", "error", "-y"]).args(args).status().is_ok_and(|s| s.success())
}

fn text_pdf(lines: &[&str]) -> Vec<u8> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};
    let mut pdf = Pdf::new();
    let (cat, tree, font) = (Ref::new(1), Ref::new(2), Ref::new(3));
    pdf.catalog(cat).pages(tree);
    let pages: Vec<Ref> = (0..lines.len()).map(|i| Ref::new(10 + i as i32 * 2)).collect();
    pdf.pages(tree).kids(pages.iter().copied()).count(lines.len() as i32);
    pdf.type1_font(font).base_font(Name(b"Helvetica"));
    for (i, line) in lines.iter().enumerate() {
        let (page, content) = (pages[i], Ref::new(11 + i as i32 * 2));
        let mut p = pdf.page(page);
        p.media_box(Rect::new(0.0, 0.0, 595.0, 842.0)).parent(tree).contents(content);
        p.resources().fonts().pair(Name(b"F1"), font);
        p.finish();
        let mut c = Content::new();
        c.begin_text().set_font(Name(b"F1"), 24.0).next_line(72.0, 700.0).show(Str(line.as_bytes())).end_text();
        c.set_fill_rgb(0.1, 0.5, 0.4).rect(72.0, 300.0, 300.0, 200.0).fill_nonzero();
        pdf.stream(content, &c.finish());
    }
    pdf.finish()
}

const FODP: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
<office:body><office:presentation>
<draw:page draw:name="One"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="3cm"><draw:text-box><text:p>First slide</text:p></draw:text-box></draw:frame></draw:page>
<draw:page draw:name="Two"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="20cm" svg:height="3cm"><draw:text-box><text:p>Second slide</text:p></draw:text-box></draw:frame></draw:page>
</office:presentation></office:body></office:document>"#;

/// Makes the samples; returns (path, kind) for each.
fn samples(dir: &Path) -> Vec<(PathBuf, Kind)> {
    let mut out = Vec::new();
    let mut add = |name: &str, kind: Kind| out.push((dir.join(name), kind));
    // Pictures
    let mut img = image::RgbaImage::new(320, 200);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = image::Rgba([(x * 255 / 320) as u8, (y * 255 / 200) as u8, 120, if x < 40 { 0 } else { 255 }]);
    }
    img.save(dir.join("Picture.png")).unwrap();
    add("Picture.png", Kind::Image);
    image::DynamicImage::ImageRgba8(img.clone()).to_rgb8().save(dir.join("Photo.jpg")).unwrap();
    add("Photo.jpg", Kind::Image);
    {
        let f = std::fs::File::create(dir.join("Moving.gif")).unwrap();
        let mut enc = image::codecs::gif::GifEncoder::new(f);
        enc.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
        for i in 0..4 {
            let fr = image::RgbaImage::from_pixel(64, 48, image::Rgba([i * 60, 100, 200 - i * 40, 255]));
            enc.encode_frame(image::Frame::from_parts(fr, 0, 0, image::Delay::from_numer_denom_ms(120, 1))).unwrap();
        }
    }
    add("Moving.gif", Kind::Image);
    std::fs::write(dir.join("Drawing.svg"), r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="60"><rect width="100" height="60" rx="8" fill="#247268"/><circle cx="50" cy="30" r="20" fill="#fff"/></svg>"##).unwrap();
    add("Drawing.svg", Kind::Image);
    if ffmpeg(&["-f", "lavfi", "-i", "testsrc=size=160x120:rate=1", "-frames:v", "1", "-c:v", "libaom-av1", "-still-picture", "1", dir.join("Still.avif").to_str().unwrap()]) {
        add("Still.avif", Kind::Image);
    }
    // Video and sound
    if ffmpeg(&["-f", "lavfi", "-i", "testsrc=size=320x240:rate=25", "-f", "lavfi", "-i", "sine=frequency=440", "-t", "2", "-c:v", "mpeg4", "-c:a", "aac", "-shortest", dir.join("Clip.mp4").to_str().unwrap()]) {
        add("Clip.mp4", Kind::Video);
    }
    if ffmpeg(&["-f", "lavfi", "-i", "sine=frequency=330", "-t", "2", dir.join("Tone.wav").to_str().unwrap()]) {
        add("Tone.wav", Kind::Audio);
    }
    // PDFs
    std::fs::write(dir.join("Pages.pdf"), text_pdf(&["Hello from page one", "Page two says hi", "And page three"])).unwrap();
    add("Pages.pdf", Kind::Pdf);
    std::fs::write(dir.join("Other.pdf"), text_pdf(&["Another file"])).unwrap();
    add("Other.pdf", Kind::Pdf);
    // Documents
    std::fs::write(dir.join("Notes.md"), "# Notes\n\nSome **bold** text.\n\n- one\n- two\n").unwrap();
    add("Notes.md", Kind::Document);
    std::fs::write(dir.join("Letter.txt"), "Dear reader,\n\nThis is a letter.\n\nBye.\n").unwrap();
    add("Letter.txt", Kind::Document);
    std::fs::write(dir.join("Page.html"), "<html><head><title>P</title></head><body><h1>Title</h1><p>Words &amp; more.</p></body></html>").unwrap();
    add("Page.html", Kind::Document);
    // Spreadsheets
    std::fs::write(dir.join("Table.csv"), "Name,Count\nApples,3\nPears,5.5\n").unwrap();
    add("Table.csv", Kind::Spreadsheet);
    {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.write_string(0, 0, "Item").unwrap();
        ws.write_number(1, 0, 42.0).unwrap();
        wb.save(dir.join("Book.xlsx")).unwrap();
    }
    add("Book.xlsx", Kind::Spreadsheet);
    // Slides (LibreOffice reads the flat XML file)
    if tools::soffice().is_some() {
        std::fs::write(dir.join("Deck.fodp"), FODP).unwrap();
        out.push((dir.join("Deck.fodp"), Kind::Presentation));
    }
    out
}

/// Does this file look like `ext`?
fn looks_like(path: &Path, ext: &str) -> Result<(), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let h = &data[..data.len().min(64)];
    let starts = |m: &[u8]| h.starts_with(m);
    let ftyp = |brands: &[&[u8]]| h.len() >= 12 && &h[4..8] == b"ftyp" && brands.iter().any(|b| &h[8..12] == *b);
    let ok = match ext {
        "png" => starts(b"\x89PNG"),
        "jpg" => starts(b"\xFF\xD8\xFF"),
        "webp" => starts(b"RIFF") && &h[8..12] == b"WEBP",
        "avif" => ftyp(&[b"avif", b"avis"]),
        "gif" => starts(b"GIF8"),
        "bmp" => starts(b"BM"),
        "tiff" => starts(b"II*\0") || starts(b"MM\0*"),
        "ico" => starts(b"\0\0\x01\0"),
        "pdf" => starts(b"%PDF"),
        "mp4" | "mov" | "m4a" => h.len() >= 8 && &h[4..8] == b"ftyp",
        "mkv" | "webm" => starts(b"\x1A\x45\xDF\xA3"),
        "mp3" => starts(b"ID3") || (h.len() > 1 && h[0] == 0xFF && h[1] & 0xE0 == 0xE0),
        "ogg" | "opus" => starts(b"OggS"),
        "flac" => starts(b"fLaC"),
        "wav" => starts(b"RIFF") && &h[8..12] == b"WAVE",
        "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp" | "epub" => starts(b"PK\x03\x04"),
        "rtf" => starts(b"{\\rtf"),
        "txt" | "html" | "csv" => std::str::from_utf8(&data).is_ok() && !data.is_empty(),
        _ => false,
    };
    if ok { Ok(()) } else { Err(format!("doesn't look like {ext}: {:02x?}", &h[..h.len().min(12)])) }
}

#[test]
fn every_format() {
    let root = match std::env::var_os("COCOON_KEEP") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("cocoon-engines-{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&root);
    let (src, out, cache) = (root.join("samples"), root.join("out"), root.join("cache"));
    for d in [&src, &out, &cache] {
        std::fs::create_dir_all(d).unwrap();
    }
    if tools::ffmpeg().is_none() {
        eprintln!("FFmpeg isn't here: video, sound and AVIF reading are skipped");
    }
    if tools::soffice().is_none() {
        eprintln!("LibreOffice isn't here: only the built-in office conversions are tried");
    }
    let samples = samples(&src);
    let mut jobs = Vec::new();
    for (path, kind) in &samples {
        for t in targets_for(*kind) {
            if cocoon_core::engines::blocked(*kind, t.key, path).is_some() || t.key == "merge" {
                continue;
            }
            let mut opts = Options::default();
            for o in Opt::ALL {
                opts.set(o, o.default_value());
            }
            if t.key == "png" && *kind == Kind::Pdf {
                opts.set(Opt::Pages, "1-2".into());
            }
            let folder = out.join(format!("{}-{}", path.file_name().unwrap().to_string_lossy(), t.key));
            std::fs::create_dir_all(&folder).unwrap();
            jobs.push(Arc::new(Job::new(path.clone(), *kind, t, opts, Some(folder), cache.clone())));
        }
    }
    // Joining: two PDFs into one, and pictures into one PDF.
    let pdfs: Vec<_> = samples.iter().filter(|(_, k)| *k == Kind::Pdf).map(|(p, _)| p.clone()).collect();
    let stage = Combine::make_stage(&cache).unwrap();
    let merge_jobs: Vec<Arc<Job>> = pdfs
        .iter()
        .map(|p| {
            let mut j = Job::new(p.clone(), Kind::Pdf, cocoon_core::formats::target(Kind::Pdf, "merge").unwrap(), Options::default(), Some(out.clone()), cache.clone());
            j.stage_dir = Some(stage.clone());
            Arc::new(j)
        })
        .collect();
    let combine = Arc::new(Combine::new(merge_jobs.clone(), out.clone(), "Combined".into(), stage));
    jobs.extend(merge_jobs);

    let n = jobs.len();
    let batch = Batch::start(jobs.clone(), vec![combine.clone()], 4, Arc::new(|| {}));
    let started = std::time::Instant::now();
    while !batch.finished() {
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(started.elapsed().as_secs() < 900, "took too long");
    }
    let mut failures = Vec::new();
    for j in &jobs {
        let st = j.status();
        let name = format!("{} -> {}", j.src.file_name().unwrap().to_string_lossy(), j.target.key);
        if st.state != State::Done {
            failures.push(format!("{name}: {:?} {}", st.state, st.error));
            continue;
        }
        if j.target.key == "merge" {
            continue;
        }
        for o in &st.outputs {
            let files: Vec<PathBuf> = if o.is_dir() { std::fs::read_dir(o).unwrap().flatten().map(|e| e.path()).collect() } else { vec![o.clone()] };
            if files.is_empty() {
                failures.push(format!("{name}: empty folder"));
            }
            for f in files {
                if let Err(e) = looks_like(&f, j.target.ext) {
                    failures.push(format!("{name}: {} {e}", f.display()));
                }
            }
        }
        println!("ok  {name}  {}", st.outputs.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>().join(", "));
    }
    match combine.result() {
        Some(Ok(p)) => {
            let pages = cocoon_core::engines::pdf::page_count(&p).unwrap();
            println!("ok  joined {} ({pages} pages)", p.display());
            if pages != 4 {
                failures.push(format!("joined PDF has {pages} pages, not 4"));
            }
        }
        other => failures.push(format!("joining failed: {other:?}")),
    }
    // Text really came out of the PDF.
    let txt = jobs.iter().find(|j| j.target.key == "txt" && j.src.ends_with("Pages.pdf")).unwrap().status().outputs[0].clone();
    let text = std::fs::read_to_string(&txt).unwrap();
    if !text.contains("page one") {
        failures.push(format!("PDF text is missing words: {text:?}"));
    }
    println!("{} conversions, {} problems", n, failures.len());
    for f in &failures {
        println!("FAIL {f}");
    }
    if std::env::var_os("COCOON_KEEP").is_none() {
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(failures.is_empty());
}
