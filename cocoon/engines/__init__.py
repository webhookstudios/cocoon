"""Picks the engine for a job and runs it."""
import shutil

from .common import Cancelled, Failed  # noqa: F401


def engine_for(kind):
    if kind in ('video', 'audio'):
        from . import media
        return media
    if kind == 'image':
        from . import image
        return image
    if kind == 'pdf':
        from . import pdf
        return pdf
    from . import office
    return office


def convert(job, report):
    try:
        engine_for(job.kind).convert(job, report)
    finally:
        for d in job.temps:
            shutil.rmtree(d, ignore_errors=True)
        job.temps.clear()


def describe(kind, path):
    """A short line about the file for the list, or ''."""
    try:
        if kind in ('video', 'audio'):
            from . import media
            return media.describe(path)
        if kind == 'image':
            from . import image
            return image.describe(path)
    except Exception:
        return ''
    return ''


def missing():
    """Plain words about what this computer can't do, for the About box and the README."""
    from .common import have
    from .office import available
    out = []
    if not available():
        out.append('Documents, slides and spreadsheets need LibreOffice.')
    if not have('pdftoppm'):
        out.append('PDFs need poppler-utils.')
    if not have('gs'):
        out.append('Making smaller PDFs needs Ghostscript.')
    return out
