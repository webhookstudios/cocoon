"""Documents, slides and spreadsheets, with LibreOffice running headless.

LibreOffice gets its own profile folder under ~/.cache/cocoon, so it never fights with a
LibreOffice window the user has open. One conversion runs at a time.
"""
import glob
import os
import shutil
import threading

from . import pdf as pdftools
from .common import Failed, cache_dir, check, place, run, temp_dir

LOCK = threading.Lock()

FILTERS = {
    'document': {
        'pdf': 'pdf:writer_pdf_Export', 'docx': 'docx:MS Word 2007 XML', 'odt': 'odt', 'rtf': 'rtf',
        'txt': 'txt:Text (encoded):UTF8', 'html': 'html:XHTML Writer File:UTF8', 'epub': 'epub',
    },
    'presentation': {
        'pdf': 'pdf:impress_pdf_Export', 'pptx': 'pptx:Impress MS PowerPoint 2007 XML', 'odp': 'odp',
        'png': 'pdf:impress_pdf_Export', 'jpg': 'pdf:impress_pdf_Export',
    },
    'spreadsheet': {
        'xlsx': 'xlsx:Calc MS Excel 2007 XML', 'ods': 'ods', 'pdf': 'pdf:calc_pdf_Export',
        'csv': 'csv:Text - txt - csv (StarCalc):44,34,76,1', 'html': 'html:HTML (StarCalc)',
    },
    'pdf': {'docx': 'docx:MS Word 2007 XML', 'odt': 'odt'},
}


def soffice():
    for name in ('soffice', 'libreoffice'):
        path = shutil.which(name)
        if path:
            return path
    for path in ('/usr/lib/libreoffice/program/soffice', '/opt/libreoffice/program/soffice'):
        if os.access(path, os.X_OK):
            return path
    return None


def available():
    return soffice() is not None


def lo_convert(job, src, filt, infilter=None):
    """Runs one LibreOffice conversion into a temp folder and returns the main file it wrote."""
    exe = soffice()
    if not exe:
        raise Failed('Documents need LibreOffice. Install libreoffice-writer, libreoffice-calc '
                     'and libreoffice-impress.')
    out = temp_dir(job)
    profile = os.path.join(cache_dir(), 'office-profile')
    cmd = [exe, f'-env:UserInstallation=file://{profile}', '--headless', '--norestore', '--nolockcheck',
           '--nodefault', '--nologo']
    if infilter:
        cmd.append(f'--infilter={infilter}')
    cmd += ['--convert-to', filt, '--outdir', out, os.path.abspath(src)]
    env = dict(os.environ)
    env.pop('SESSION_MANAGER', None)
    with LOCK:
        check(job)
        text = run(job, cmd, timeout=900, env=env)
    ext = filt.split(':', 1)[0]
    found = glob.glob(os.path.join(out, '*.' + ext))
    if not found:
        last = text.splitlines()[-1] if text else ''
        raise Failed("LibreOffice couldn't convert this file" + (f': {last}' if 'Error' in last else '.'))
    return found[0], out


def convert(job, report):
    kind, key = job.kind, job.target.key
    filt = FILTERS.get(kind, {}).get(key)
    if not filt:
        raise Failed(f'{job.target.label} is not available for this file')
    infilter = 'writer_pdf_import' if kind == 'pdf' else None
    report(None)
    path, folder = lo_convert(job, job.src, filt, infilter)
    if kind == 'presentation' and key in ('png', 'jpg'):
        report(0.5)
        pdftools.pages_to_images(job, path, key, job.opts.get('dpi', '150'), '', report, start=0.5)
        return
    main = place(job, path)
    # HTML can come with pictures beside it; keep them next to the page.
    for extra in os.listdir(folder):
        p = os.path.join(folder, extra)
        dest = os.path.join(os.path.dirname(main), extra)
        if os.path.isfile(p) and not os.path.exists(dest):
            shutil.move(p, dest)
            job.extras.append(dest)
    report(1.0)
