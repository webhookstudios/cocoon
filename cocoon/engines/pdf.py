"""PDFs, with poppler's tools (pdftoppm, pdftotext, pdftohtml, pdfunite) and Ghostscript."""
import os
import re
import shutil

from ..formats import parse_pages
from .common import Failed, check, have, out_folder, place, run, stem_of, temp_dir, unique_path

NEEDS = 'PDFs need poppler-utils. Install it with: sudo apt install poppler-utils'
GS_SETTINGS = {'high': '/printer', 'balanced': '/ebook', 'small': '/screen'}


def need(tool, package='poppler-utils'):
    if not have(tool):
        raise Failed(f'This needs {tool}. Install it with: sudo apt install {package}')


def page_count(job, path):
    need('pdfinfo')
    text = run(job, ['pdfinfo', path], timeout=60)
    m = re.search(r'^Pages:\s+(\d+)', text, re.M)
    if not m:
        raise Failed("Couldn't read how many pages this PDF has")
    return int(m.group(1))


def pages_to_images(job, path, key, dpi, pages_text, report, start=0.0):
    """Each chosen page as a picture. One page -> one file beside the source; more -> a folder."""
    need('pdftoppm')
    count = page_count(job, path)
    try:
        pages = parse_pages(pages_text, count)
    except ValueError as e:
        raise Failed(str(e))
    stem = stem_of(job.src)
    if len(pages) == 1:
        folder = None
        dest_dir = job.stage_dir or out_folder(job)
    else:
        folder = unique_path(job.stage_dir or out_folder(job), stem, '')
        os.makedirs(folder)
        job.outputs.append(folder)
        dest_dir = folder
    tmp = temp_dir(job)
    fmt = ['-png'] if key == 'png' else ['-jpeg', '-jpegopt', 'quality=90']
    width = len(str(max(pages)))
    for i, n in enumerate(pages):
        check(job)
        base = os.path.join(tmp, f'p{n}')
        run(job, ['pdftoppm', '-r', str(dpi), '-f', str(n), '-l', str(n), '-singlefile', *fmt, path, base])
        made = base + ('.png' if key == 'png' else '.jpg')
        if folder:
            final = os.path.join(dest_dir, f'{stem} {"page" if job.kind == "pdf" else "slide"} {n:0{width}d}.{key}')
            shutil.move(made, final)
        else:
            final = unique_path(dest_dir, stem, key)
            shutil.move(made, final)
            job.outputs.append(final)
        report(start + (1 - start) * (i + 1) / len(pages))


def convert(job, report):
    key = job.target.key
    src = job.src
    if key in ('png', 'jpg'):
        pages_to_images(job, src, key, job.opts.get('dpi', '150'), job.opts.get('pages', ''), report)
    elif key == 'txt':
        need('pdftotext')
        count = page_count(job, src)
        try:
            pages = parse_pages(job.opts.get('pages', ''), count)
        except ValueError as e:
            raise Failed(str(e))
        tmp = os.path.join(temp_dir(job), 'out.txt')
        report(None)
        if pages == list(range(min(pages), max(pages) + 1)):
            run(job, ['pdftotext', '-layout', '-f', str(min(pages)), '-l', str(max(pages)), src, tmp])
        else:
            with open(tmp, 'w') as out:
                for n in pages:
                    part = tmp + f'.{n}'
                    run(job, ['pdftotext', '-layout', '-f', str(n), '-l', str(n), src, part])
                    out.write(open(part, encoding='utf-8', errors='replace').read())
        place(job, tmp)
    elif key == 'html':
        need('pdftohtml')
        report(None)
        base = os.path.join(temp_dir(job), 'out')
        run(job, ['pdftohtml', '-s', '-noframes', '-dataurls', '-q', src, base])
        made = base + '.html'
        if not os.path.exists(made):
            raise Failed('pdftohtml wrote nothing')
        place(job, made)
    elif key in ('docx', 'odt'):
        from . import office
        office.convert(job, report)
        return
    elif key == 'small':
        need('gs', 'ghostscript')
        report(None)
        tmp = os.path.join(temp_dir(job), 'out.pdf')
        q = job.opts.get('quality', 'balanced')
        run(job, ['gs', '-q', '-dSAFER', '-dBATCH', '-dNOPAUSE', '-sDEVICE=pdfwrite', '-dCompatibilityLevel=1.6',
                  f'-dPDFSETTINGS={GS_SETTINGS[q]}', '-dDetectDuplicateImages=true', f'-sOutputFile={tmp}', src])
        if os.path.getsize(tmp) >= os.path.getsize(src):
            shutil.copyfile(src, tmp)
            job.note = 'Already as small as it gets; saved a copy'
        place(job, tmp, stem=stem_of(src) + ' (smaller)')
    elif key == 'merge':
        # Each file is just handed on; the group combines them afterwards.
        tmp = os.path.join(temp_dir(job), 'out.pdf')
        shutil.copyfile(src, tmp)
        place(job, tmp)
    else:
        raise Failed(f'Unknown PDF output {key}')
    report(1.0)


def unite(parts, dest):
    need('pdfunite')

    class _J:
        cancelled = False
        proc = None
    run(_J(), ['pdfunite', *parts, dest])
