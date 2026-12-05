//! Pictures, in Rust: the `image` library for most formats, resvg for SVG, jxl-oxide for
//! JPEG XL, libwebp for WebP, and FFmpeg for what none of them read (HEIC, AVIF).
//! Saved pictures never carry the camera details (location, camera model).

use std::io::{BufReader, Cursor};
use std::path::Path;

use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::codecs::webp::WebPDecoder;
use image::{AnimationDecoder, DynamicImage, Frame, ImageDecoder, ImageReader, RgbImage, RgbaImage};

use crate::formats::{Opt, ext_of};
use crate::jobs::{Ctl, Fail, Job, Res, fail};

/// Read by FFmpeg rather than the picture libraries.
const BY_FFMPEG: &[&str] = &["heic", "heif", "avif"];

fn quality(q: &str) -> u8 {
    match q {
        "high" => 92,
        "small" => 68,
        _ => 82,
    }
}

/// Every frame of a picture, and how long each shows (ms). One frame for still pictures.
pub struct Frames {
    pub frames: Vec<DynamicImage>,
    pub delays: Vec<u32>,
}

fn open_err(e: impl std::fmt::Display) -> Fail {
    Fail::Failed(format!("Couldn't open this picture: {e}"))
}

fn render_svg(path: &Path, max_side: Option<u32>) -> Res<DynamicImage> {
    let data = std::fs::read(path)?;
    let mut opt = resvg::usvg::Options { resources_dir: path.parent().map(Path::to_path_buf), ..Default::default() };
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_data(&data, &opt).map_err(open_err)?;
    let size = tree.size();
    // A drawing has no size of its own in pixels: aim for the chosen size, or 1024.
    let side = max_side.unwrap_or(1024) as f32;
    let scale = side / size.width().max(size.height()).max(1.0);
    let (w, h) = ((size.width() * scale).round().max(1.0) as u32, (size.height() * scale).round().max(1.0) as u32);
    let mut pix = resvg::tiny_skia::Pixmap::new(w, h).ok_or_else(|| open_err("it is too large"))?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pix.as_mut());
    let mut out = RgbaImage::new(w, h);
    for (o, p) in out.pixels_mut().zip(pix.pixels()) {
        let c = p.demultiply();
        *o = image::Rgba([c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Ok(DynamicImage::ImageRgba8(out))
}

fn animation(frames: impl AnimationDecoder<'static>) -> Res<Frames> {
    let mut out = Frames { frames: vec![], delays: vec![] };
    for f in frames.into_frames() {
        let f = f.map_err(open_err)?;
        let (n, d) = f.delay().numer_denom_ms();
        out.delays.push(if d == 0 { 100 } else { (n / d).max(20) });
        out.frames.push(DynamicImage::ImageRgba8(f.into_buffer()));
    }
    if out.frames.is_empty() {
        return Err(open_err("it has no pictures in it"));
    }
    Ok(out)
}

fn still(img: DynamicImage) -> Frames {
    Frames { frames: vec![img], delays: vec![] }
}

pub fn open(ctl: &Ctl, path: &Path, max_side: Option<u32>, scratch: impl FnOnce() -> Res<std::path::PathBuf>) -> Res<Frames> {
    let ext = ext_of(path);
    match ext.as_str() {
        "svg" | "svgz" => return Ok(still(render_svg(path, max_side)?)),
        "jxl" => {
            let f = std::fs::File::open(path)?;
            let dec = jxl_oxide::integration::JxlDecoder::new(f).map_err(open_err)?;
            return Ok(still(DynamicImage::from_decoder(dec).map_err(open_err)?));
        }
        e if BY_FFMPEG.contains(&e) => return by_ffmpeg(ctl, path, scratch),
        _ => {}
    }
    let bytes = std::fs::read(path)?;
    let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().map_err(open_err)?;
    match reader.format() {
        Some(image::ImageFormat::Gif) => {
            let dec = GifDecoder::new(BufReader::new(Cursor::new(bytes))).map_err(open_err)?;
            let frames = animation(dec)?;
            return Ok(if frames.frames.len() == 1 { still(frames.frames.into_iter().next().unwrap()) } else { frames });
        }
        Some(image::ImageFormat::WebP) => {
            let dec = WebPDecoder::new(Cursor::new(bytes.clone())).map_err(open_err)?;
            if dec.has_animation() {
                return animation(dec);
            }
        }
        _ => {}
    }
    match reader.into_decoder() {
        Ok(mut dec) => {
            let orientation = dec.orientation().ok();
            let mut img = DynamicImage::from_decoder(dec).map_err(open_err)?;
            if let Some(o) = orientation {
                img.apply_orientation(o);
            }
            Ok(still(img))
        }
        // Something the picture libraries don't know: FFmpeg may.
        Err(first) => by_ffmpeg(ctl, path, scratch).map_err(|_| open_err(first)),
    }
}

fn by_ffmpeg(ctl: &Ctl, path: &Path, scratch: impl FnOnce() -> Res<std::path::PathBuf>) -> Res<Frames> {
    let png = scratch()?.join("decoded.png");
    super::media::decode_picture(ctl, path, &png)?;
    Ok(still(image::open(&png).map_err(open_err)?))
}

fn fit(img: DynamicImage, side: Option<u32>) -> DynamicImage {
    match side {
        Some(s) if img.width().max(img.height()) > s => img.resize(s, s, image::imageops::FilterType::Lanczos3),
        _ => img,
    }
}

fn has_alpha(img: &DynamicImage) -> bool {
    img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p[3] < 255)
}

/// No transparency: put it on white.
pub fn flat(img: &DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    let mut out = RgbImage::new(rgba.width(), rgba.height());
    for (o, p) in out.pixels_mut().zip(rgba.pixels()) {
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        *o = image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]);
    }
    out
}

pub fn jpeg_bytes(img: &RgbImage, q: u8) -> Res<Vec<u8>> {
    let mut buf = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, q);
    img.write_with_encoder(enc).map_err(|e| Fail::Failed(format!("Couldn't save the JPEG: {e}")))?;
    Ok(buf)
}

fn save_err(e: impl std::fmt::Display) -> Fail {
    Fail::Failed(format!("Couldn't save the picture: {e}"))
}

pub fn convert(job: &Job) -> Res {
    let key = job.target.key;
    let size = job.opts.number(Opt::ImageSize);
    let q = quality(&job.opts.text(Opt::Quality));
    let pics = open(&job.ctl, &job.src, size, || job.temp_dir())?;
    job.check()?;
    job.report(Some(0.4));
    let animated = pics.frames.len() > 1;
    let frames: Vec<DynamicImage> = pics.frames.into_iter().map(|f| fit(f, size)).collect();
    let first = &frames[0];
    let tmp = job.temp_dir()?.join(format!("out.{}", job.target.ext));
    let (w, h) = (first.width(), first.height());
    match key {
        "jpg" => std::fs::write(&tmp, jpeg_bytes(&flat(first), q)?)?,
        "png" => first.save_with_format(&tmp, image::ImageFormat::Png).map_err(save_err)?,
        "webp" => {
            if animated {
                let mut config = webp::WebPConfig::new().map_err(|_| save_err("WebP isn't available"))?;
                config.quality = q as f32;
                let rgba: Vec<RgbaImage> = frames.iter().map(|f| f.to_rgba8()).collect();
                let mut enc = webp::AnimEncoder::new(w, h, &config);
                let mut at = 0_i32;
                for (f, d) in rgba.iter().zip(&pics.delays) {
                    // Frames of a different size can't go in one animation.
                    if f.width() == w && f.height() == h {
                        enc.add_frame(webp::AnimFrame::from_rgba(f.as_raw(), w, h, at));
                    }
                    at += *d as i32;
                }
                std::fs::write(&tmp, &*enc.encode())?;
            } else {
                let lossless = job.opts.text(Opt::Quality) == "high" && has_alpha(first) && w.max(h) <= 1024;
                let data = if first.color().has_alpha() {
                    let rgba = first.to_rgba8();
                    let e = webp::Encoder::from_rgba(rgba.as_raw(), w, h);
                    if lossless { e.encode_lossless() } else { e.encode(q as f32) }.to_vec()
                } else {
                    let rgb = first.to_rgb8();
                    webp::Encoder::from_rgb(rgb.as_raw(), w, h).encode(q as f32).to_vec()
                };
                std::fs::write(&tmp, data)?;
            }
        }
        "gif" => {
            let file = std::fs::File::create(&tmp)?;
            let mut enc = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
            if animated {
                enc.set_repeat(Repeat::Infinite).map_err(save_err)?;
                for (i, f) in frames.iter().enumerate() {
                    job.check()?;
                    let d = *pics.delays.get(i).unwrap_or(&100);
                    enc.encode_frame(Frame::from_parts(f.to_rgba8(), 0, 0, image::Delay::from_numer_denom_ms(d, 1))).map_err(save_err)?;
                    job.report(Some(0.4 + 0.6 * (i + 1) as f32 / frames.len() as f32));
                }
            } else {
                enc.encode_frame(Frame::new(first.to_rgba8())).map_err(save_err)?;
            }
        }
        "bmp" => {
            let img = if first.color().has_alpha() { DynamicImage::ImageRgba8(first.to_rgba8()) } else { DynamicImage::ImageRgb8(first.to_rgb8()) };
            img.save_with_format(&tmp, image::ImageFormat::Bmp).map_err(save_err)?;
        }
        "tiff" => {
            let file = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
            let mut enc = tiff::encoder::TiffEncoder::new(file).map_err(save_err)?.with_compression(tiff::encoder::Compression::Lzw);
            if first.color().has_alpha() {
                enc.write_image::<tiff::encoder::colortype::RGBA8>(w, h, first.to_rgba8().as_raw()).map_err(save_err)?;
            } else {
                enc.write_image::<tiff::encoder::colortype::RGB8>(w, h, first.to_rgb8().as_raw()).map_err(save_err)?;
            }
        }
        "ico" => std::fs::write(&tmp, ico_bytes(first)?)?,
        "avif" => {
            let file = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
            let enc = image::codecs::avif::AvifEncoder::new_with_speed_quality(file, 7, q);
            let img = if first.color().has_alpha() { DynamicImage::ImageRgba8(first.to_rgba8()) } else { DynamicImage::ImageRgb8(first.to_rgb8()) };
            img.write_with_encoder(enc).map_err(save_err)?;
        }
        "pdf" => std::fs::write(&tmp, picture_pdf(first, 150.0)?)?,
        _ => return fail(format!("Unknown picture format {key}")),
    }
    job.report(Some(1.0));
    job.place(&tmp, None, None)?;
    Ok(())
}

/// A Windows icon holding the usual sizes, each as PNG.
fn ico_bytes(img: &DynamicImage) -> Res<Vec<u8>> {
    let rgba = img.to_rgba8();
    let side = rgba.width().max(rgba.height());
    let mut square = RgbaImage::new(side, side);
    image::imageops::overlay(&mut square, &rgba, ((side - rgba.width()) / 2) as i64, ((side - rgba.height()) / 2) as i64);
    let square = DynamicImage::ImageRgba8(square);
    let mut pngs = Vec::new();
    for s in [16, 24, 32, 48, 64, 128, 256].into_iter().filter(|s| *s <= side.max(16)) {
        let small = square.resize_exact(s, s, image::imageops::FilterType::Lanczos3).to_rgba8();
        let mut buf = Vec::new();
        small.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).map_err(save_err)?;
        pngs.push((s, buf));
    }
    let frames: Vec<image::codecs::ico::IcoFrame> =
        pngs.iter().map(|(s, b)| image::codecs::ico::IcoFrame::with_encoded(b.as_slice(), *s, *s, image::ExtendedColorType::Rgba8)).collect::<Result<_, _>>().map_err(save_err)?;
    let mut out = Vec::new();
    image::codecs::ico::IcoEncoder::new(&mut out).encode_images(&frames).map_err(save_err)?;
    Ok(out)
}

/// One page the size of the picture at `dpi`, holding it as a JPEG.
pub fn picture_pdf(img: &DynamicImage, dpi: f32) -> Res<Vec<u8>> {
    use pdf_writer::{Filter, Finish, Name, Pdf, Rect, Ref};
    let rgb = flat(img);
    let jpeg = jpeg_bytes(&rgb, 90)?;
    let (w, h) = (rgb.width() as f32 * 72.0 / dpi, rgb.height() as f32 * 72.0 / dpi);
    let (catalog, tree, page, content, picture) = (Ref::new(1), Ref::new(2), Ref::new(3), Ref::new(4), Ref::new(5));
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids([page]).count(1);
    let mut p = pdf.page(page);
    p.media_box(Rect::new(0.0, 0.0, w, h)).parent(tree).contents(content);
    p.resources().x_objects().pair(Name(b"Im0"), picture);
    p.finish();
    let mut x = pdf.image_xobject(picture, &jpeg);
    x.filter(Filter::DctDecode);
    x.width(rgb.width() as i32);
    x.height(rgb.height() as i32);
    x.color_space().device_rgb();
    x.bits_per_component(8);
    x.finish();
    let mut ops = pdf_writer::Content::new();
    ops.save_state().transform([w, 0.0, 0.0, h, 0.0, 0.0]).x_object(Name(b"Im0")).restore_state();
    pdf.stream(content, &ops.finish());
    Ok(pdf.finish())
}

pub fn describe(path: &Path) -> String {
    let ext = ext_of(path);
    if ext == "svg" || ext == "svgz" {
        return "Drawing".into();
    }
    if let Ok((w, h)) = image::image_dimensions(path) {
        return format!("{w}×{h}");
    }
    if ext == "jxl" {
        if let Ok(i) = std::fs::File::open(path).map_err(|_| ()).and_then(|f| jxl_oxide::integration::JxlDecoder::new(f).map_err(|_| ())) {
            let (w, h) = i.dimensions();
            return format!("{w}×{h}");
        }
    }
    if BY_FFMPEG.contains(&ext.as_str()) {
        return super::media::describe(path).rsplit(" · ").next().unwrap_or("").to_string();
    }
    String::new()
}
