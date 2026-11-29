"""Pictures, with Pillow. GdkPixbuf reads what Pillow can't (HEIC, AVIF, JPEG XL, SVG) and writes
AVIF and JPEG XL."""
import io
import os

import gi

gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf  # noqa: E402
from PIL import Image, ImageOps, ImageSequence  # noqa: E402

from .common import Failed, check, place, temp_dir  # noqa: E402

PIXBUF_FIRST = {'.heic', '.heif', '.avif', '.jxl', '.svg', '.svgz'}
QUALITY = {'high': 92, 'balanced': 82, 'small': 68}


def pixbuf_formats(writable=False):
    out = set()
    for f in GdkPixbuf.Pixbuf.get_formats():
        if not writable or f.is_writable():
            out.add(f.get_name())
    return out


def open_frames(path, max_side=None):
    """All frames of a picture as RGBA/RGB Pillow images, plus per-frame durations (ms)."""
    ext = os.path.splitext(path)[1].lower()
    img = None
    if ext not in PIXBUF_FIRST:
        try:
            img = Image.open(path)
            img.load()
        except Exception:
            img = None
    if img is None:
        try:
            if ext in ('.svg', '.svgz') and max_side:
                pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(path, max_side, max_side, True)
            elif ext in ('.svg', '.svgz'):
                pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(path, 1024, 1024, True)  # vector: pick a size
            else:
                pb = GdkPixbuf.Pixbuf.new_from_file(path)
            pb = pb.apply_embedded_orientation() or pb
            ok, data = pb.save_to_bufferv('png', [], [])
            img = Image.open(io.BytesIO(data))
            img.load()
        except Exception as e:
            raise Failed(f"Couldn't open this picture: {getattr(e, 'message', e)}")
    frames, durations = [], []
    if getattr(img, 'n_frames', 1) > 1:
        for fr in ImageSequence.Iterator(img):
            frames.append(fr.convert('RGBA'))
            durations.append(fr.info.get('duration', img.info.get('duration', 100)) or 100)
    else:
        img = ImageOps.exif_transpose(img)
        if img.mode not in ('RGB', 'RGBA', 'L', 'LA'):
            img = img.convert('RGBA' if 'transparency' in img.info or img.mode in ('P', 'PA') else 'RGB')
        frames = [img]
    return frames, durations


def fit(img, choice):
    if choice in (None, '', 'original'):
        return img
    side = int(choice)
    if max(img.size) <= side:
        return img
    img = img.copy()
    img.thumbnail((side, side), Image.Resampling.LANCZOS)
    return img


def flat(img, background=(255, 255, 255)):
    """No transparency: put it on white."""
    if img.mode in ('RGBA', 'LA') or (img.mode == 'P' and 'transparency' in img.info):
        img = img.convert('RGBA')
        base = Image.new('RGB', img.size, background)
        base.paste(img, mask=img.getchannel('A'))
        return base
    return img.convert('RGB') if img.mode != 'RGB' else img


def save_pixbuf(img, path, fmt, quality):
    img = img.convert('RGBA')
    buf = io.BytesIO()
    img.save(buf, 'PNG')
    loader = GdkPixbuf.PixbufLoader.new_with_type('png')
    loader.write(buf.getvalue())
    loader.close()
    pb = loader.get_pixbuf()
    try:
        pb.savev(path, fmt, ['quality'], [str(quality)])
    except Exception:
        pb.savev(path, fmt, [], [])


def convert(job, report):
    key = job.target.key
    size = job.opts.get('image_size', 'original')
    q = QUALITY[job.opts.get('quality', 'balanced')]
    frames, durations = open_frames(job.src, None if size == 'original' else int(size))
    check(job)
    report(0.4)
    frames = [fit(f, size) for f in frames]
    animated = len(frames) > 1
    tmp = os.path.join(temp_dir(job), 'out.' + job.target.ext)
    first = frames[0]
    if key == 'jpg':
        flat(first).save(tmp, 'JPEG', quality=q, optimize=True, progressive=True)
    elif key == 'png':
        first.save(tmp, 'PNG', optimize=False, compress_level=6)
    elif key == 'webp':
        if animated:
            first.save(tmp, 'WEBP', save_all=True, append_images=frames[1:], duration=durations, loop=0,
                       quality=q, method=4)
        else:
            first.save(tmp, 'WEBP', quality=q, method=4, lossless=job.opts.get('quality') == 'high'
                       and first.mode in ('RGBA', 'LA') and max(first.size) <= 1024)
    elif key == 'gif':
        if animated:
            first.save(tmp, 'GIF', save_all=True, append_images=frames[1:], duration=durations, loop=0,
                       disposal=2)
        else:
            img = first
            if img.mode in ('RGBA', 'LA'):
                img = img.convert('RGBA')
                alpha = img.getchannel('A')
                pal = img.convert('RGB').quantize(colors=255)
                pal.paste(255, mask=alpha.point(lambda a: 255 if a < 128 else 0))
                pal.save(tmp, 'GIF', transparency=255)
            else:
                img.convert('RGB').quantize(colors=256).save(tmp, 'GIF')
    elif key == 'bmp':
        (first if first.mode in ('RGB', 'RGBA', 'L') else first.convert('RGBA')).save(tmp, 'BMP')
    elif key == 'tiff':
        first.save(tmp, 'TIFF', compression='tiff_lzw')
    elif key == 'ico':
        img = first.convert('RGBA')
        side = max(img.size)
        square = Image.new('RGBA', (side, side), (0, 0, 0, 0))
        square.paste(img, ((side - img.width) // 2, (side - img.height) // 2))
        if side > 256:
            square = square.resize((256, 256), Image.Resampling.LANCZOS)
        sizes = [(s, s) for s in (16, 24, 32, 48, 64, 128, 256) if s <= square.width] or [(square.width,) * 2]
        square.save(tmp, 'ICO', sizes=sizes)
    elif key == 'pdf':
        flat(first).save(tmp, 'PDF', resolution=150.0)
    elif key == 'avif':
        if key not in pixbuf_formats(writable=True):
            raise Failed('Saving AVIF needs heif-gdk-pixbuf and libheif-plugin-aomenc. '
                         'Install them with: sudo apt install heif-gdk-pixbuf libheif-plugin-aomenc')
        save_pixbuf(first, tmp, key, q)
    else:
        raise Failed(f'Unknown picture format {key}')
    report(1.0)
    place(job, tmp)


def describe(path):
    try:
        if os.path.splitext(path)[1].lower() in PIXBUF_FIRST:
            raise ValueError('let GdkPixbuf read it')
        with Image.open(path) as img:
            w, h = img.size
    except Exception:
        try:
            info = GdkPixbuf.Pixbuf.get_file_info(path)
            if not info or not info[0]:
                return ''
            w, h = info[1], info[2]
        except Exception:
            return ''
    return f'{w}×{h}'
