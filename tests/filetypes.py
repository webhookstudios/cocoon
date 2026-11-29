"""Checks that a file really is what its extension says, by looking inside it."""
import os
import zipfile


def _head(path, n=64):
    with open(path, 'rb') as f:
        return f.read(n)


def _zip_has(path, name, mimetype=None):
    try:
        with zipfile.ZipFile(path) as z:
            names = z.namelist()
            if mimetype:
                return z.read('mimetype').decode().strip() == mimetype
            return any(n.startswith(name) for n in names)
    except Exception:
        return False


def _media(path, video, audio):
    import gi
    gi.require_version('Gst', '1.0')
    gi.require_version('GstPbutils', '1.0')
    from gi.repository import Gst, GstPbutils
    Gst.init(None)
    try:
        info = GstPbutils.Discoverer.new(10 * Gst.SECOND).discover_uri(Gst.filename_to_uri(path))
    except Exception:
        return False
    has_v = any(not s.is_image() for s in info.get_video_streams())
    has_a = bool(info.get_audio_streams())
    return info.get_duration() > 0 and has_v == video and has_a == audio


def is_type(path, ext, video=True, audio=True):
    """True if the file at path is a real, non-empty ext file. For video, also checks the streams."""
    if not os.path.isfile(path) or os.path.getsize(path) == 0:
        return False
    h = _head(path)
    ext = ext.lower()
    if ext == 'png':
        return h.startswith(b'\x89PNG\r\n\x1a\n')
    if ext in ('jpg', 'jpeg'):
        return h.startswith(b'\xff\xd8\xff')
    if ext == 'webp':
        return h[:4] == b'RIFF' and h[8:12] == b'WEBP'
    if ext == 'avif':
        return h[4:8] == b'ftyp' and b'avif' in h[8:32]
    if ext == 'jxl':
        return h.startswith(b'\xff\x0a') or h[4:8] == b'JXL '
    if ext == 'gif':
        return h[:6] in (b'GIF87a', b'GIF89a')
    if ext == 'bmp':
        return h.startswith(b'BM')
    if ext in ('tif', 'tiff'):
        return h[:4] in (b'II*\x00', b'MM\x00*')
    if ext == 'ico':
        return h[:4] == b'\x00\x00\x01\x00'
    if ext == 'pdf':
        return h.startswith(b'%PDF-')
    if ext == 'docx':
        return _zip_has(path, 'word/document.xml')
    if ext == 'pptx':
        return _zip_has(path, 'ppt/presentation.xml')
    if ext == 'xlsx':
        return _zip_has(path, 'xl/workbook.xml')
    if ext == 'odt':
        return _zip_has(path, '', 'application/vnd.oasis.opendocument.text')
    if ext == 'odp':
        return _zip_has(path, '', 'application/vnd.oasis.opendocument.presentation')
    if ext == 'ods':
        return _zip_has(path, '', 'application/vnd.oasis.opendocument.spreadsheet')
    if ext == 'epub':
        return _zip_has(path, '', 'application/epub+zip')
    if ext == 'rtf':
        return h.startswith(b'{\\rtf')
    if ext == 'html':
        text = open(path, 'rb').read(4096).lower()
        return b'<html' in text or b'<!doctype html' in text
    if ext in ('txt', 'csv'):
        try:
            open(path, encoding='utf-8').read()
            return True
        except UnicodeDecodeError:
            return False
    if ext in ('mp4', 'mov', 'mkv', 'webm'):
        container = {'mp4': h[4:8] == b'ftyp', 'mov': h[4:8] in (b'ftyp', b'moov', b'wide', b'mdat'),
                     'mkv': h.startswith(b'\x1a\x45\xdf\xa3'), 'webm': h.startswith(b'\x1a\x45\xdf\xa3')}[ext]
        return container and _media(path, video, audio)
    if ext in ('mp3', 'm4a', 'ogg', 'opus', 'flac', 'wav'):
        container = {'mp3': h.startswith(b'ID3') or h[:2] in (b'\xff\xfb', b'\xff\xf3', b'\xff\xfa'),
                     'm4a': h[4:8] == b'ftyp', 'ogg': h.startswith(b'OggS'), 'opus': h.startswith(b'OggS'),
                     'flac': h.startswith(b'fLaC'), 'wav': h[:4] == b'RIFF' and h[8:12] == b'WAVE'}[ext]
        return container and _media(path, False, True)
    raise ValueError(f'no check for {ext}')
