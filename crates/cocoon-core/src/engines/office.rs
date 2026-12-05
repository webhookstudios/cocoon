//! Documents, slides and spreadsheets. LibreOffice does the work when it is installed,
//! running in the background with its own settings folder so it never fights with a
//! LibreOffice window that is open; one conversion at a time. Without it, Cocoon still does
//! what it can on its own: spreadsheets to CSV, XLSX and web pages, and the text of
//! documents to plain text and web pages.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::formats::{Kind, Opt, ext_of};
use crate::jobs::{Fail, Job, Res, fail, move_file};
use crate::tools;

static LOCK: Mutex<()> = Mutex::new(());

fn filter(kind: Kind, key: &str) -> Option<&'static str> {
    Some(match (kind, key) {
        (Kind::Document, "pdf") => "pdf:writer_pdf_Export",
        (Kind::Document, "docx") => "docx:MS Word 2007 XML",
        (Kind::Document, "odt") => "odt",
        (Kind::Document, "rtf") => "rtf",
        (Kind::Document, "txt") => "txt:Text (encoded):UTF8",
        (Kind::Document, "html") => "html:XHTML Writer File:UTF8",
        (Kind::Document, "epub") => "epub",
        (Kind::Presentation, "pdf" | "png" | "jpg") => "pdf:impress_pdf_Export",
        (Kind::Presentation, "pptx") => "pptx:Impress MS PowerPoint 2007 XML",
        (Kind::Presentation, "odp") => "odp",
        (Kind::Spreadsheet, "xlsx") => "xlsx:Calc MS Excel 2007 XML",
        (Kind::Spreadsheet, "ods") => "ods",
        (Kind::Spreadsheet, "pdf") => "pdf:calc_pdf_Export",
        (Kind::Spreadsheet, "csv") => "csv:Text - txt - csv (StarCalc):44,34,76,1",
        (Kind::Spreadsheet, "html") => "html:HTML (StarCalc)",
        (Kind::Pdf, "docx") => "docx:MS Word 2007 XML",
        (Kind::Pdf, "odt") => "odt",
        _ => return None,
    })
}

const SHEETS: &[&str] = &["xlsx", "xlsm", "xlsb", "xls", "xla", "ods", "csv", "tsv"];
const TEXTS: &[&str] = &["docx", "docm", "dotx", "odt", "ott", "txt", "md", "html", "htm", "xhtml"];

/// Whether Cocoon can make this without LibreOffice.
pub fn native(kind: Kind, target: &str, path: &Path) -> bool {
    let ext = ext_of(path);
    match kind {
        Kind::Spreadsheet => SHEETS.contains(&ext.as_str()) && matches!(target, "csv" | "xlsx" | "html"),
        Kind::Document => TEXTS.contains(&ext.as_str()) && matches!(target, "txt" | "html") && !(ext == "txt" && target == "txt"),
        _ => false,
    }
}

/// Runs one LibreOffice conversion into a temp folder; returns the main file and the folder.
fn lo_convert(job: &Job, src: &Path, filt: &str, infilter: Option<&str>) -> Res<(PathBuf, PathBuf)> {
    let Some(exe) = tools::soffice() else {
        return fail("This needs LibreOffice, which isn't installed. Get it free from libreoffice.org, then try again.");
    };
    let out = job.temp_dir()?;
    let profile = job.cache.join("office-profile");
    let mut c = tools::command(exe);
    c.arg(format!("-env:UserInstallation={}", tools::file_url(&profile)));
    c.args(["--headless", "--norestore", "--nolockcheck", "--nodefault", "--nologo"]);
    if let Some(f) = infilter {
        c.arg(format!("--infilter={f}"));
    }
    c.arg("--convert-to").arg(filt).arg("--outdir").arg(&out).arg(src);
    c.env_remove("SESSION_MANAGER");
    let text = {
        let _one = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        job.check()?;
        tools::run(&job.ctl, c, Duration::from_secs(900), |_| {})?
    };
    let ext = filt.split(':').next().unwrap_or(filt);
    let found = std::fs::read_dir(&out)?.flatten().map(|e| e.path()).find(|p| ext_of(p) == ext);
    match found {
        Some(f) => Ok((f, out)),
        None => {
            let last = text.lines().map(str::trim).filter(|l| !l.is_empty()).next_back().unwrap_or("");
            fail(format!("LibreOffice couldn't convert this file{}", if last.contains("Error") { format!(": {last}") } else { ".".into() }))
        }
    }
}

pub fn convert(job: &Job) -> Res {
    let (kind, key) = (job.kind, job.target.key);
    let use_native = native(kind, key, &job.src) && (tools::soffice().is_none() || ext_of(&job.src) == "md" || kind == Kind::Spreadsheet && matches!(ext_of(&job.src).as_str(), "csv" | "tsv"));
    if use_native {
        return native_convert(job);
    }
    let Some(filt) = filter(kind, key) else { return fail(format!("{} isn't available for this file", job.target.label)) };
    let infilter = match (kind, ext_of(&job.src).as_str()) {
        (Kind::Pdf, _) => Some("writer_pdf_import"),
        // Opened as a web page, LibreOffice can't save RTF or EPUB; as a document it can.
        (Kind::Document, "html" | "htm" | "xhtml") => Some("HTML (StarWriter)"),
        _ => None,
    };
    job.report(None);
    let (path, folder) = lo_convert(job, &job.src, filt, infilter)?;
    if kind == Kind::Presentation && matches!(key, "png" | "jpg") {
        job.report(Some(0.5));
        let dpi = job.opts.number(Opt::Dpi).unwrap_or(150) as f32;
        return super::pdf::pages_to_images(job, &path, key, dpi, "", 0.5);
    }
    let main = job.place(&path, None, None)?;
    // A web page can come with pictures beside it; keep them next to the page.
    if let (Ok(rd), Some(dest_dir)) = (std::fs::read_dir(&folder), main.parent()) {
        for e in rd.flatten() {
            let p = e.path();
            let dest = dest_dir.join(e.file_name());
            if p.is_file() && !dest.exists() && move_file(&p, &dest).is_ok() {
                job.add_extra(dest);
            }
        }
    }
    Ok(())
}

fn native_convert(job: &Job) -> Res {
    let key = job.target.key;
    let tmp = job.temp_dir()?.join(format!("out.{}", job.target.ext));
    job.report(None);
    if job.kind == Kind::Spreadsheet {
        let book = super::sheet::read(&job.src)?;
        job.check()?;
        match key {
            "csv" => super::sheet::write_csv(&book, &tmp)?,
            "xlsx" => super::sheet::write_xlsx(&book, &tmp)?,
            _ => super::sheet::write_html(&book, &job.stem(), &tmp)?,
        }
    } else {
        let ext = ext_of(&job.src);
        let body = std::fs::read(&job.src)?;
        if key == "html" && ext == "md" {
            let text = String::from_utf8_lossy(&body);
            let mut html = String::new();
            pulldown_cmark::html::push_html(&mut html, pulldown_cmark::Parser::new_ext(&text, pulldown_cmark::Options::all()));
            std::fs::write(&tmp, page(&job.stem(), &html))?;
        } else {
            let paras = paragraphs(&job.src, &ext, &body)?;
            if key == "txt" {
                std::fs::write(&tmp, paras.join("\n\n") + "\n")?;
            } else {
                let inner: String = paras.iter().map(|p| format!("<p>{}</p>\n", escape(p).replace('\n', "<br>\n"))).collect();
                std::fs::write(&tmp, page(&job.stem(), &inner))?;
            }
        }
    }
    job.place(&tmp, None, None)?;
    if tools::soffice().is_none() && job.kind == Kind::Document {
        job.note("Text only; install LibreOffice to keep the layout");
    }
    Ok(())
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn page(title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>body{{font-family:sans-serif;max-width:46em;margin:2em auto;padding:0 1em;line-height:1.5}}table{{border-collapse:collapse}}td,th{{border:1px solid #ccc;padding:.2em .5em}}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    )
}

/// The text of a document, paragraph by paragraph.
fn paragraphs(path: &Path, ext: &str, body: &[u8]) -> Res<Vec<String>> {
    let text = match ext {
        "docx" | "docm" | "dotx" => xml_text(path, "word/document.xml", b"p", b"t", &[b"tab"], &[b"br", b"cr"])?,
        "odt" | "ott" => xml_text(path, "content.xml", b"p", b"", &[b"tab"], &[b"line-break"])?,
        "html" | "htm" | "xhtml" => strip_html(&String::from_utf8_lossy(body)),
        _ => String::from_utf8_lossy(body).replace("\r\n", "\n"),
    };
    Ok(text.split("\n\n").map(|p| p.trim_matches('\n').to_string()).filter(|p| !p.trim().is_empty()).collect())
}

/// Text out of an office file's XML: `para` ends a paragraph; inside `text` elements (or
/// anywhere, when empty) text is kept; `tabs` and `breaks` are tab and line-break elements.
fn xml_text(path: &Path, member: &str, para: &[u8], text: &[u8], tabs: &[&[u8]], breaks: &[&[u8]]) -> Res<String> {
    use quick_xml::events::Event;
    let bad = || Fail::Failed("Couldn't read this document. It may be damaged.".into());
    let file = std::fs::File::open(path)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| bad())?;
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name(member).map_err(|_| bad())?, &mut xml).map_err(|_| bad())?;
    let mut r = quick_xml::Reader::from_str(&xml);
    let mut out = String::new();
    let mut inside = text.is_empty();
    let local = |n: &[u8]| n.rsplit(|b| *b == b':').next().unwrap_or(n).to_vec();
    loop {
        match r.read_event().map_err(|_| bad())? {
            Event::Start(e) => {
                let n = local(e.name().as_ref());
                if !text.is_empty() && n == text {
                    inside = true;
                }
            }
            Event::Empty(e) => {
                let n = local(e.name().as_ref());
                if tabs.contains(&n.as_slice()) {
                    out.push('\t');
                } else if breaks.contains(&n.as_slice()) {
                    out.push('\n');
                } else if n == b"s" && text.is_empty() {
                    let count = e.try_get_attribute("text:c").ok().flatten().and_then(|a| String::from_utf8_lossy(&a.value).parse().ok()).unwrap_or(1);
                    out.push_str(&" ".repeat(count));
                } else if n == para || (text.is_empty() && n == b"h") {
                    out.push_str("\n\n");
                }
            }
            Event::End(e) => {
                let n = local(e.name().as_ref());
                if !text.is_empty() && n == text {
                    inside = false;
                } else if n == para || (text.is_empty() && n == b"h") {
                    out.push_str("\n\n");
                }
            }
            Event::Text(t) if inside => out.push_str(&t.unescape().map(|c| c.into_owned()).unwrap_or_default()),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

/// Rough text of a web page: tags out, blocks as paragraphs, common entities back.
fn strip_html(html: &str) -> String {
    let lower = html.to_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let bytes = html.as_bytes();
    let mut space = false;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let end = html[i..].find('>').map(|e| i + e + 1).unwrap_or(bytes.len());
            let tag = lower[i + 1..end.saturating_sub(1).max(i + 1)].trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '>' || c == '/').next().unwrap_or("").to_string();
            if tag == "script" || tag == "style" || tag == "head" {
                let close = format!("</{tag}");
                i = lower[end..].find(&close).map(|e| end + e).and_then(|s| html[s..].find('>').map(|g| s + g + 1)).unwrap_or(bytes.len());
                continue;
            }
            if matches!(tag.as_str(), "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "tr" | "section" | "article" | "blockquote" | "pre") {
                out.push_str("\n\n");
            } else if tag == "br" {
                out.push('\n');
            } else if tag == "td" || tag == "th" {
                out.push('\t');
            }
            i = end;
        } else {
            let next = html[i..].find('<').map(|n| i + n).unwrap_or(bytes.len());
            let raw = &html[i..next];
            let chunk = raw.split_whitespace().collect::<Vec<_>>().join(" ");
            if raw.starts_with(char::is_whitespace) {
                space = true;
            }
            if !chunk.is_empty() {
                if space && !out.is_empty() && !out.ends_with(['\n', ' ', '\t']) {
                    out.push(' ');
                }
                out.push_str(&chunk);
                space = raw.ends_with(char::is_whitespace);
            }
            i = next;
        }
    }
    out.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    #[test]
    fn html_text() {
        let t = super::strip_html("<html><head><title>x</title></head><body><h1>Hi</h1><p>One &amp; <b>two</b></p><script>no()</script><p>Three</p></body></html>");
        let paras: Vec<&str> = t.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect();
        assert_eq!(paras, vec!["Hi", "One & two", "Three"]);
    }
}
