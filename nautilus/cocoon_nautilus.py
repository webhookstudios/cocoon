"""Cocoon for Files (Nautilus): adds "Convert To" to the right-click menu of selected files.

The submenu lists the usual formats for what is selected (only ones every selected file can
become) and "Other Formats and Options…", which opens Cocoon with the files. Picking a format
converts straight away, next to the originals.

Needs python3-nautilus. Installed to /usr/share/nautilus-python/extensions/ (deb) or
~/.local/share/nautilus-python/extensions/ (install.sh).
"""
import os
import shutil
import subprocess

import gi

# Ubuntu 26.04 ships the bindings as Nautilus 4.1; older releases call it 4.0.
for _version in ('4.1', '4.0'):
    try:
        gi.require_version('Nautilus', _version)
        break
    except ValueError:
        continue
from gi.repository import GObject, Nautilus  # noqa: E402

# A short copy of cocoon/formats.py: which kind each extension is, and the quick choices per kind.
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
QUICK = {
    'video': [('mp4', 'MP4 Video'), ('webm', 'WebM Video'), ('gif', 'Animated GIF'), ('mp3', 'MP3 Audio')],
    'audio': [('mp3', 'MP3'), ('m4a', 'M4A'), ('ogg', 'OGG'), ('flac', 'FLAC'), ('wav', 'WAV')],
    'image': [('png', 'PNG'), ('jpg', 'JPEG'), ('webp', 'WebP'), ('pdf', 'PDF')],
    'document': [('pdf', 'PDF'), ('docx', 'Word Document (DOCX)'), ('odt', 'OpenDocument Text'),
                 ('txt', 'Plain Text')],
    'presentation': [('pdf', 'PDF'), ('pptx', 'PPTX'), ('png', 'PNG Pictures')],
    'spreadsheet': [('xlsx', 'XLSX'), ('ods', 'OpenDocument Sheet'), ('csv', 'CSV'), ('pdf', 'PDF')],
    'pdf': [('png', 'PNG Pictures'), ('jpg', 'JPEG Pictures'), ('txt', 'Plain Text'),
            ('docx', 'Word Document (DOCX)'), ('small', 'Smaller PDF')],
}
SAME = {'jpeg': 'jpg', 'jpe': 'jpg', 'tif': 'tiff', 'htm': 'html'}


def cocoon_command():
    """Files may be started without ~/.local/bin on its PATH, so that is checked by hand."""
    found = shutil.which('cocoon')
    if found:
        return found
    for path in (os.path.expanduser('~/.local/bin/cocoon'), '/usr/bin/cocoon'):
        if os.access(path, os.X_OK):
            return path
    return None


def local_path(file_info):
    if file_info.get_uri_scheme() != 'file' or file_info.is_directory():
        return None
    location = file_info.get_location()
    return location.get_path() if location else None


def ext_of(path):
    e = os.path.splitext(path)[1].lower().lstrip('.')
    return SAME.get(e, e)


def run(args):
    command = cocoon_command()
    if not command:
        subprocess.run(['notify-send', '--app-name=Cocoon', 'Cocoon is not installed',
                        'The cocoon command could not be found.'], check=False)
        return
    # start_new_session keeps the window open if Files is closed. Paths come after "--".
    subprocess.Popen([command, *args], start_new_session=True, stdin=subprocess.DEVNULL,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


class CocoonExtension(GObject.GObject, Nautilus.MenuProvider):
    def get_file_items(self, *args):
        files = args[-1]
        paths = [p for p in (local_path(f) for f in files) if p]
        kinds = {EXT_KIND.get(ext_of(p)) for p in paths}
        if not paths or None in kinds:
            return []
        top = Nautilus.MenuItem(name='Cocoon::ConvertTo', label='Convert To',
                                tip='Save copies of these files in another format')
        sub = Nautilus.Menu()
        top.set_submenu(sub)
        common = None
        for kind in kinds:
            keys = [k for k, _l in QUICK[kind]]
            common = keys if common is None else [k for k in common if k in keys]
        labels = dict(lbl for kind in kinds for lbl in QUICK[kind])
        own = {ext_of(p) for p in paths}
        for key in common:
            if len(own) == 1 and key in own:
                continue
            item = Nautilus.MenuItem(name=f'Cocoon::To::{key}', label=labels[key],
                                     tip=f'Convert to {labels[key]} next to the originals')
            item.connect('activate', lambda _i, k=key: run(['--to', k, '--now', '--', *paths]))
            sub.append_item(item)
        more = Nautilus.MenuItem(name='Cocoon::More', label='Other Formats and Options…',
                                 tip='Open these files in Cocoon')
        more.connect('activate', lambda _i: run(['--', *paths]))
        sub.append_item(more)
        return [top]

    def get_background_items(self, *args):
        return []
