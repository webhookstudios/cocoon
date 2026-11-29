"""What kind of file something is, and what it can become.

Each kind has a list of targets. A target is a key (used in settings and on the command line),
a label for the menus, the extension it writes and the options that matter for it.
"""
import os

KINDS = {
    'video': ('Videos', 'video-x-generic-symbolic'),
    'audio': ('Music and audio', 'audio-x-generic-symbolic'),
    'image': ('Pictures', 'image-x-generic-symbolic'),
    'document': ('Documents', 'x-office-document-symbolic'),
    'presentation': ('Presentations', 'x-office-presentation-symbolic'),
    'spreadsheet': ('Spreadsheets', 'x-office-spreadsheet-symbolic'),
    'pdf': ('PDFs', 'x-office-document-symbolic'),
}
ORDER = list(KINDS)

EXTENSIONS = {
    'video': 'mp4 m4v mkv webm avi mov wmv asf flv mpg mpeg ts mts m2ts 3gp 3g2 ogv vob dv',
    'audio': 'mp3 m4a m4b aac flac ogg oga opus wav wave wma aiff aif aifc ape wv mka ac3 amr',
    'image': 'png jpg jpeg jpe jfif webp gif bmp tif tiff ico heic heif avif jxl svg svgz tga qoi ppm pgm pbm pnm',
    'document': 'doc docx docm dot dotx odt ott rtf txt html htm xhtml epub wpd pages abw fodt md',
    'presentation': 'ppt pptx pptm pps ppsx pot potx odp otp fodp key',
    'spreadsheet': 'xls xlsx xlsm xlsb xlt xltx ods ots fods csv tsv numbers',
    'pdf': 'pdf',
}
EXT_KIND = {ext: kind for kind, exts in EXTENSIONS.items() for ext in exts.split()}

# Used when the extension is missing or unknown.
MIME_KIND = (
    ('video/', 'video'), ('audio/', 'audio'), ('image/', 'image'), ('application/pdf', 'pdf'),
    ('application/vnd.oasis.opendocument.text', 'document'),
    ('application/vnd.oasis.opendocument.presentation', 'presentation'),
    ('application/vnd.oasis.opendocument.spreadsheet', 'spreadsheet'),
    ('application/vnd.openxmlformats-officedocument.wordprocessingml', 'document'),
    ('application/vnd.openxmlformats-officedocument.presentationml', 'presentation'),
    ('application/vnd.openxmlformats-officedocument.spreadsheetml', 'spreadsheet'),
    ('application/msword', 'document'), ('application/vnd.ms-powerpoint', 'presentation'),
    ('application/vnd.ms-excel', 'spreadsheet'), ('application/rtf', 'document'),
    ('text/csv', 'spreadsheet'), ('text/plain', 'document'), ('text/html', 'document'),
    ('application/x-matroska', 'video'), ('application/ogg', 'audio'),
)


class Target:
    def __init__(self, key, label, ext, options=(), engine=None, many=False):
        self.key = key
        self.label = label
        self.ext = ext
        self.options = tuple(options)
        self.engine = engine
        self.many = many  # may write one file per page

    def __repr__(self):
        return f'Target({self.key})'


V = ('quality', 'video_size', 'audio')
A = ('quality',)
I = ('image_size',)
IQ = ('quality', 'image_size')
P = ('pages', 'dpi')

TARGETS = {
    'video': [
        Target('mp4', 'MP4 video', 'mp4', V), Target('webm', 'WebM video', 'webm', V),
        Target('mkv', 'MKV video', 'mkv', V), Target('mov', 'MOV video', 'mov', V),
        Target('gif', 'Animated GIF', 'gif', ('gif_size', 'fps')),
        Target('mp3', 'MP3 audio', 'mp3', A), Target('m4a', 'M4A audio', 'm4a', A),
        Target('ogg', 'OGG audio', 'ogg', A), Target('opus', 'Opus audio', 'opus', A),
        Target('flac', 'FLAC audio (lossless)', 'flac'), Target('wav', 'WAV audio (uncompressed)', 'wav'),
    ],
    'audio': [
        Target('mp3', 'MP3', 'mp3', A), Target('m4a', 'M4A', 'm4a', A), Target('ogg', 'OGG', 'ogg', A),
        Target('opus', 'Opus', 'opus', A), Target('flac', 'FLAC (lossless)', 'flac'),
        Target('wav', 'WAV (uncompressed)', 'wav'),
    ],
    'image': [
        Target('png', 'PNG', 'png', I), Target('jpg', 'JPEG', 'jpg', IQ), Target('webp', 'WebP', 'webp', IQ),
        Target('avif', 'AVIF', 'avif', IQ), Target('gif', 'GIF', 'gif', I),
        Target('bmp', 'BMP', 'bmp', I), Target('tiff', 'TIFF', 'tiff', I), Target('ico', 'Icon (ICO)', 'ico'),
        Target('pdf', 'PDF', 'pdf', ('image_size', 'combine')),
    ],
    'document': [
        Target('pdf', 'PDF', 'pdf', ('combine',)), Target('docx', 'Word document (DOCX)', 'docx'),
        Target('odt', 'OpenDocument text (ODT)', 'odt'), Target('rtf', 'Rich text (RTF)', 'rtf'),
        Target('txt', 'Plain text', 'txt'), Target('html', 'Web page (HTML)', 'html'),
        Target('epub', 'E-book (EPUB)', 'epub'),
    ],
    'presentation': [
        Target('pdf', 'PDF', 'pdf', ('combine',)), Target('pptx', 'PPTX', 'pptx'),
        Target('odp', 'OpenDocument slides (ODP)', 'odp'),
        Target('png', 'PNG pictures, one per slide', 'png', ('dpi',), many=True),
        Target('jpg', 'JPEG pictures, one per slide', 'jpg', ('dpi',), many=True),
    ],
    'spreadsheet': [
        Target('xlsx', 'XLSX', 'xlsx'), Target('ods', 'OpenDocument sheet (ODS)', 'ods'),
        Target('csv', 'CSV (first sheet)', 'csv'), Target('pdf', 'PDF', 'pdf', ('combine',)),
        Target('html', 'Web page (HTML)', 'html'),
    ],
    'pdf': [
        Target('png', 'PNG pictures, one per page', 'png', P, many=True),
        Target('jpg', 'JPEG pictures, one per page', 'jpg', P, many=True),
        Target('txt', 'Plain text', 'txt', ('pages',)), Target('docx', 'Word document (DOCX)', 'docx'),
        Target('odt', 'OpenDocument text (ODT)', 'odt'), Target('html', 'Web page (HTML)', 'html'),
        Target('small', 'Smaller PDF', 'pdf', ('quality',)), Target('merge', 'One PDF from all of these', 'pdf'),
    ],
}

# Choices for each option: (value, label). The first one is the default.
OPTIONS = {
    'quality': ('Quality', [('balanced', 'Balanced'), ('high', 'Best quality'), ('small', 'Smallest file')]),
    'video_size': ('Picture size', [('original', 'Same as the original'), ('2160', '4K (2160p)'),
                                    ('1080', 'Full HD (1080p)'), ('720', 'HD (720p)'), ('480', 'Small (480p)')]),
    'audio': ('Sound', [('keep', 'Keep the sound'), ('remove', 'Remove the sound')]),
    'gif_size': ('Width', [('480', '480 pixels'), ('320', '320 pixels'), ('640', '640 pixels'),
                           ('800', '800 pixels')]),
    'fps': ('Frames per second', [('12', '12'), ('8', '8'), ('15', '15'), ('24', '24')]),
    'image_size': ('Picture size', [('original', 'Same as the original'), ('3840', 'Up to 3840 pixels'),
                                    ('1920', 'Up to 1920 pixels'), ('1280', 'Up to 1280 pixels'),
                                    ('800', 'Up to 800 pixels'), ('256', 'Up to 256 pixels')]),
    'dpi': ('Detail', [('150', 'Screen (150 dpi)'), ('96', 'Small (96 dpi)'), ('300', 'Print (300 dpi)')]),
    'pages': ('Pages', None),  # free text: "1-3, 5"; empty means all
    'combine': ('Combine into one PDF', bool),
}


def defaults():
    out = {}
    for key, (_label, choices) in OPTIONS.items():
        if choices is None:
            out[key] = ''
        elif choices is bool:
            out[key] = False
        else:
            out[key] = choices[0][0]
    return out


def kind_of(path):
    ext = os.path.splitext(path)[1].lower().lstrip('.')
    if ext in EXT_KIND:
        return EXT_KIND[ext]
    try:
        import gi
        gi.require_version('Gio', '2.0')
        from gi.repository import Gio
        info = Gio.File.new_for_path(path).query_info('standard::content-type', 0, None)
        mime = Gio.content_type_get_mime_type(info.get_content_type()) or ''
    except Exception:
        return None
    for prefix, kind in MIME_KIND:
        if mime.startswith(prefix):
            return kind
    return None


def targets_for(kind):
    return TARGETS.get(kind, [])


def target(kind, key):
    for t in TARGETS.get(kind, []):
        if t.key == key:
            return t
    return None


def default_target(kind, path=None):
    """The first target that isn't the file's own format."""
    ext = os.path.splitext(path or '')[1].lower().lstrip('.')
    same = {'jpeg': 'jpg', 'jpe': 'jpg', 'tif': 'tiff', 'htm': 'html'}.get(ext, ext)
    for t in TARGETS.get(kind, []):
        if t.key != same:
            return t
    return None


def parse_pages(text, count):
    """'1-3, 5' -> [1, 2, 3, 5] (1-based, within count). Empty means every page."""
    text = (text or '').strip()
    if not text:
        return list(range(1, count + 1))
    pages = []
    for part in text.replace(';', ',').split(','):
        part = part.strip()
        if not part:
            continue
        if '-' in part:
            a, b = part.split('-', 1)
            a = int(a) if a.strip() else 1
            b = int(b) if b.strip() else count
        else:
            a = b = int(part)
        for n in range(max(1, a), min(count, b) + 1):
            if n not in pages:
                pages.append(n)
    if not pages:
        raise ValueError(f'No pages in "{text}" (this file has {count})')
    return pages


def human_size(n):
    for unit in ('bytes', 'KB', 'MB', 'GB'):
        if n < 1024 or unit == 'GB':
            return f'{n:.0f} {unit}' if unit == 'bytes' else f'{n:.1f} {unit}'
        n /= 1024
    return ''
