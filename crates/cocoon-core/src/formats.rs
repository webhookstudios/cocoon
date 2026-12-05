//! What kind of file something is, and what it can become.
//!
//! Each kind has a list of targets. A target is a key (used in settings and on the command
//! line), a label for the menus, the extension it writes and the options that matter for it.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Video,
    Audio,
    Image,
    Document,
    Presentation,
    Spreadsheet,
    Pdf,
}

pub const ORDER: [Kind; 7] = [Kind::Video, Kind::Audio, Kind::Image, Kind::Document, Kind::Presentation, Kind::Spreadsheet, Kind::Pdf];

impl Kind {
    /// The key used in settings files (the same as Cocoon 1.x).
    pub fn key(self) -> &'static str {
        match self {
            Kind::Video => "video",
            Kind::Audio => "audio",
            Kind::Image => "image",
            Kind::Document => "document",
            Kind::Presentation => "presentation",
            Kind::Spreadsheet => "spreadsheet",
            Kind::Pdf => "pdf",
        }
    }

    pub fn from_key(key: &str) -> Option<Kind> {
        ORDER.into_iter().find(|k| k.key() == key)
    }

    pub fn title(self) -> &'static str {
        match self {
            Kind::Video => "Videos",
            Kind::Audio => "Music and audio",
            Kind::Image => "Pictures",
            Kind::Document => "Documents",
            Kind::Presentation => "Presentations",
            Kind::Spreadsheet => "Spreadsheets",
            Kind::Pdf => "PDFs",
        }
    }

    /// What a combined PDF of this kind is called.
    pub fn combined_stem(self) -> &'static str {
        match self {
            Kind::Image => "Pictures",
            Kind::Document => "Documents",
            Kind::Presentation => "Slides",
            Kind::Spreadsheet => "Spreadsheets",
            _ => "Combined",
        }
    }

    fn extensions(self) -> &'static str {
        match self {
            Kind::Video => "mp4 m4v mkv webm avi mov wmv asf flv mpg mpeg ts mts m2ts 3gp 3g2 ogv vob dv",
            Kind::Audio => "mp3 m4a m4b aac flac ogg oga opus wav wave wma aiff aif aifc ape wv mka ac3 amr",
            Kind::Image => "png jpg jpeg jpe jfif webp gif bmp tif tiff ico heic heif avif jxl svg svgz tga qoi ppm pgm pbm pnm",
            Kind::Document => "doc docx docm dot dotx odt ott rtf txt html htm xhtml epub wpd pages abw fodt md",
            Kind::Presentation => "ppt pptx pptm pps ppsx pot potx odp otp fodp key",
            Kind::Spreadsheet => "xls xlsx xlsm xlsb xlt xltx ods ots fods csv tsv numbers",
            Kind::Pdf => "pdf",
        }
    }

    /// Every extension Cocoon reads, by kind (for file dialogs and installers).
    pub fn all_extensions(self) -> Vec<&'static str> {
        self.extensions().split_whitespace().collect()
    }
}

/// Lower-case extension without the dot, or "".
pub fn ext_of(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// What kind of file this is: by its extension, or, when that says nothing, by its first bytes.
pub fn kind_of(path: &Path) -> Option<Kind> {
    let ext = ext_of(path);
    if !ext.is_empty() {
        if let Some(k) = ORDER.into_iter().find(|k| k.extensions().split_whitespace().any(|e| e == ext)) {
            return Some(k);
        }
    }
    sniff(path)
}

fn sniff(path: &Path) -> Option<Kind> {
    use std::io::Read;
    let mut head = [0_u8; 64];
    let n = std::fs::File::open(path).ok()?.read(&mut head).ok()?;
    let h = &head[..n];
    let starts = |m: &[u8]| h.starts_with(m);
    if starts(b"%PDF") {
        return Some(Kind::Pdf);
    }
    if starts(b"\x89PNG") || starts(b"\xFF\xD8\xFF") || starts(b"GIF8") || starts(b"BM") || starts(b"II*\0") || starts(b"MM\0*") {
        return Some(Kind::Image);
    }
    if starts(b"RIFF") && h.len() >= 12 {
        return match &h[8..12] {
            b"WEBP" => Some(Kind::Image),
            b"WAVE" => Some(Kind::Audio),
            b"AVI " => Some(Kind::Video),
            _ => None,
        };
    }
    if h.len() >= 12 && &h[4..8] == b"ftyp" {
        return match &h[8..12] {
            b"avif" | b"avis" | b"heic" | b"heix" | b"mif1" | b"msf1" => Some(Kind::Image),
            b"M4A " | b"M4B " => Some(Kind::Audio),
            _ => Some(Kind::Video),
        };
    }
    if starts(b"\x1A\x45\xDF\xA3") {
        return Some(Kind::Video);
    }
    if starts(b"ID3") || starts(b"fLaC") || starts(b"OggS") || (h.len() > 1 && h[0] == 0xFF && h[1] & 0xE0 == 0xE0) {
        return Some(Kind::Audio);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opt {
    Quality,
    VideoSize,
    Sound,
    GifSize,
    Fps,
    ImageSize,
    Dpi,
    Pages,
    Combine,
}

pub enum Choices {
    /// (value, label); the first is the default.
    List(&'static [(&'static str, &'static str)]),
    /// Free text such as "1-3, 5"; empty means all.
    Text,
    /// On or off; off by default.
    Switch,
}

impl Opt {
    pub const ALL: [Opt; 9] = [Opt::Quality, Opt::VideoSize, Opt::Sound, Opt::GifSize, Opt::Fps, Opt::ImageSize, Opt::Dpi, Opt::Pages, Opt::Combine];

    /// The key used in settings files (the same as Cocoon 1.x).
    pub fn key(self) -> &'static str {
        match self {
            Opt::Quality => "quality",
            Opt::VideoSize => "video_size",
            Opt::Sound => "audio",
            Opt::GifSize => "gif_size",
            Opt::Fps => "fps",
            Opt::ImageSize => "image_size",
            Opt::Dpi => "dpi",
            Opt::Pages => "pages",
            Opt::Combine => "combine",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Opt::Quality => "Quality",
            Opt::VideoSize | Opt::ImageSize => "Picture size",
            Opt::Sound => "Sound",
            Opt::GifSize => "Width",
            Opt::Fps => "Frames per second",
            Opt::Dpi => "Detail",
            Opt::Pages => "Pages",
            Opt::Combine => "Combine into one PDF",
        }
    }

    pub fn choices(self) -> Choices {
        match self {
            Opt::Quality => Choices::List(&[("balanced", "Balanced"), ("high", "Best quality"), ("small", "Smallest file")]),
            Opt::VideoSize => Choices::List(&[
                ("original", "Same as the original"),
                ("2160", "4K (2160p)"),
                ("1080", "Full HD (1080p)"),
                ("720", "HD (720p)"),
                ("480", "Small (480p)"),
            ]),
            Opt::Sound => Choices::List(&[("keep", "Keep the sound"), ("remove", "Remove the sound")]),
            Opt::GifSize => Choices::List(&[("480", "480 pixels"), ("320", "320 pixels"), ("640", "640 pixels"), ("800", "800 pixels")]),
            Opt::Fps => Choices::List(&[("12", "12"), ("8", "8"), ("15", "15"), ("24", "24")]),
            Opt::ImageSize => Choices::List(&[
                ("original", "Same as the original"),
                ("3840", "Up to 3840 pixels"),
                ("1920", "Up to 1920 pixels"),
                ("1280", "Up to 1280 pixels"),
                ("800", "Up to 800 pixels"),
                ("256", "Up to 256 pixels"),
            ]),
            Opt::Dpi => Choices::List(&[("150", "Screen (150 dpi)"), ("96", "Small (96 dpi)"), ("300", "Print (300 dpi)")]),
            Opt::Pages => Choices::Text,
            Opt::Combine => Choices::Switch,
        }
    }

    /// The default value, as stored.
    pub fn default_value(self) -> serde_json::Value {
        match self.choices() {
            Choices::List(l) => serde_json::Value::String(l[0].0.into()),
            Choices::Text => serde_json::Value::String(String::new()),
            Choices::Switch => serde_json::Value::Bool(false),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Target {
    pub key: &'static str,
    pub label: &'static str,
    pub ext: &'static str,
    pub options: &'static [Opt],
    /// May write one file per page or slide.
    pub many: bool,
}

const fn t(key: &'static str, label: &'static str, ext: &'static str, options: &'static [Opt]) -> Target {
    Target { key, label, ext, options, many: false }
}

const fn many(key: &'static str, label: &'static str, ext: &'static str, options: &'static [Opt]) -> Target {
    Target { key, label, ext, options, many: true }
}

const V: &[Opt] = &[Opt::Quality, Opt::VideoSize, Opt::Sound];
const A: &[Opt] = &[Opt::Quality];
const I: &[Opt] = &[Opt::ImageSize];
const IQ: &[Opt] = &[Opt::Quality, Opt::ImageSize];
const P: &[Opt] = &[Opt::Pages, Opt::Dpi];
const C: &[Opt] = &[Opt::Combine];
const NONE: &[Opt] = &[];

static VIDEO: [Target; 11] = [
    t("mp4", "MP4 video", "mp4", V),
    t("webm", "WebM video", "webm", V),
    t("mkv", "MKV video", "mkv", V),
    t("mov", "MOV video", "mov", V),
    t("gif", "Animated GIF", "gif", &[Opt::GifSize, Opt::Fps]),
    t("mp3", "MP3 audio", "mp3", A),
    t("m4a", "M4A audio", "m4a", A),
    t("ogg", "OGG audio", "ogg", A),
    t("opus", "Opus audio", "opus", A),
    t("flac", "FLAC audio (lossless)", "flac", NONE),
    t("wav", "WAV audio (uncompressed)", "wav", NONE),
];
static AUDIO: [Target; 6] = [
    t("mp3", "MP3", "mp3", A),
    t("m4a", "M4A", "m4a", A),
    t("ogg", "OGG", "ogg", A),
    t("opus", "Opus", "opus", A),
    t("flac", "FLAC (lossless)", "flac", NONE),
    t("wav", "WAV (uncompressed)", "wav", NONE),
];
static IMAGE: [Target; 9] = [
    t("png", "PNG", "png", I),
    t("jpg", "JPEG", "jpg", IQ),
    t("webp", "WebP", "webp", IQ),
    t("avif", "AVIF", "avif", IQ),
    t("gif", "GIF", "gif", I),
    t("bmp", "BMP", "bmp", I),
    t("tiff", "TIFF", "tiff", I),
    t("ico", "Icon (ICO)", "ico", NONE),
    t("pdf", "PDF", "pdf", &[Opt::ImageSize, Opt::Combine]),
];
static DOCUMENT: [Target; 7] = [
    t("pdf", "PDF", "pdf", C),
    t("docx", "Word document (DOCX)", "docx", NONE),
    t("odt", "OpenDocument text (ODT)", "odt", NONE),
    t("rtf", "Rich text (RTF)", "rtf", NONE),
    t("txt", "Plain text", "txt", NONE),
    t("html", "Web page (HTML)", "html", NONE),
    t("epub", "E-book (EPUB)", "epub", NONE),
];
static PRESENTATION: [Target; 5] = [
    t("pdf", "PDF", "pdf", C),
    t("pptx", "PPTX", "pptx", NONE),
    t("odp", "OpenDocument slides (ODP)", "odp", NONE),
    many("png", "PNG pictures, one per slide", "png", &[Opt::Dpi]),
    many("jpg", "JPEG pictures, one per slide", "jpg", &[Opt::Dpi]),
];
static SPREADSHEET: [Target; 5] = [
    t("xlsx", "XLSX", "xlsx", NONE),
    t("ods", "OpenDocument sheet (ODS)", "ods", NONE),
    t("csv", "CSV (first sheet)", "csv", NONE),
    t("pdf", "PDF", "pdf", C),
    t("html", "Web page (HTML)", "html", NONE),
];
static PDF: [Target; 8] = [
    many("png", "PNG pictures, one per page", "png", P),
    many("jpg", "JPEG pictures, one per page", "jpg", P),
    t("txt", "Plain text", "txt", &[Opt::Pages]),
    t("docx", "Word document (DOCX)", "docx", NONE),
    t("odt", "OpenDocument text (ODT)", "odt", NONE),
    t("html", "Web page (HTML)", "html", &[Opt::Pages]),
    t("small", "Smaller PDF", "pdf", A),
    t("merge", "One PDF from all of these", "pdf", NONE),
];

pub fn targets_for(kind: Kind) -> &'static [Target] {
    match kind {
        Kind::Video => &VIDEO,
        Kind::Audio => &AUDIO,
        Kind::Image => &IMAGE,
        Kind::Document => &DOCUMENT,
        Kind::Presentation => &PRESENTATION,
        Kind::Spreadsheet => &SPREADSHEET,
        Kind::Pdf => &PDF,
    }
}

pub fn target(kind: Kind, key: &str) -> Option<&'static Target> {
    targets_for(kind).iter().find(|t| t.key == key)
}

/// The first target that isn't the file's own format.
pub fn default_target(kind: Kind, path: Option<&Path>) -> &'static Target {
    let ext = path.map(ext_of).unwrap_or_default();
    let same = match ext.as_str() {
        "jpeg" | "jpe" | "jfif" => "jpg",
        "tif" => "tiff",
        "htm" => "html",
        e => e,
    };
    targets_for(kind).iter().find(|t| t.key != same).unwrap_or(&targets_for(kind)[0])
}

/// "1-3, 5" -> [1, 2, 3, 5] (1-based, within count). Empty means every page.
pub fn parse_pages(text: &str, count: usize) -> Result<Vec<usize>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok((1..=count).collect());
    }
    let bad = || format!("“{text}” isn’t a list of pages. Write them like 1-3, 5");
    let mut pages = Vec::new();
    for part in text.replace(';', ",").split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (a, b) = if let Some((a, b)) = part.split_once('-') {
            let a = if a.trim().is_empty() { 1 } else { a.trim().parse().map_err(|_| bad())? };
            let b = if b.trim().is_empty() { count } else { b.trim().parse().map_err(|_| bad())? };
            (a, b)
        } else {
            let n: usize = part.parse().map_err(|_| bad())?;
            (n, n)
        };
        for n in a.max(1)..=b.min(count) {
            if !pages.contains(&n) {
                pages.push(n);
            }
        }
    }
    if pages.is_empty() {
        return Err(format!("No pages in “{text}” (this file has {count})"));
    }
    Ok(pages)
}

pub fn human_size(n: u64) -> String {
    let mut v = n as f64;
    for unit in ["bytes", "KB", "MB", "GB"] {
        if v < 1024.0 || unit == "GB" {
            return if unit == "bytes" { format!("{v:.0} {unit}") } else { format!("{v:.1} {unit}") };
        }
        v /= 1024.0;
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages() {
        assert_eq!(parse_pages("", 3).unwrap(), vec![1, 2, 3]);
        assert_eq!(parse_pages("1-3, 5", 9).unwrap(), vec![1, 2, 3, 5]);
        assert_eq!(parse_pages("-2; 8-", 9).unwrap(), vec![1, 2, 8, 9]);
        assert_eq!(parse_pages("2-99", 4).unwrap(), vec![2, 3, 4]);
        assert!(parse_pages("12", 4).is_err());
        assert!(parse_pages("a", 4).is_err());
    }

    #[test]
    fn kinds() {
        assert_eq!(kind_of(Path::new("/x/Song.FLAC")), Some(Kind::Audio));
        assert_eq!(kind_of(Path::new("deck.pptx")), Some(Kind::Presentation));
        assert_eq!(kind_of(Path::new("nothing.xyz")), None);
        assert_eq!(default_target(Kind::Image, Some(Path::new("a.png"))).key, "jpg");
        assert_eq!(default_target(Kind::Image, Some(Path::new("a.jpeg"))).key, "png");
        assert_eq!(human_size(2048), "2.0 KB");
    }
}
