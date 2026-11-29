#!/usr/bin/python3
"""Converts every sample to every format Cocoon offers for it and checks each result's real type.

    python3 tests/engines.py SAMPLES_DIR      (make the samples with tests/make_samples.py)

Results go to a throwaway folder; the samples are left alone.
"""
import os
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
tmp = tempfile.mkdtemp(prefix='cocoon-engines-')
os.environ['XDG_CACHE_HOME'] = os.path.join(tmp, 'cache')

from cocoon import engines, formats  # noqa: E402
from cocoon.jobs import Combine, Job, finish_combine, run_job  # noqa: E402
from filetypes import is_type  # noqa: E402

SAMPLES = os.path.abspath(sys.argv[1])
failures = []


def check(what, ok, extra=''):
    print(('ok   ' if ok else 'FAIL ') + what + (f'  ({extra})' if extra and not ok else ''), flush=True)
    if not ok:
        failures.append(what)


def convert(name, key, outdir, **opts):
    src = os.path.join(SAMPLES, name)
    kind = formats.kind_of(src)
    t = formats.target(kind, key)
    o = formats.defaults()
    o.update(opts)
    job = Job(src, kind, t, o, outdir)
    start = time.time()
    run_job(job, lambda j: None)
    job.seconds = time.time() - start
    return job


def files_in(path):
    return sorted(os.path.join(path, f) for f in os.listdir(path)) if os.path.isdir(path) else [path]


for name in sorted(os.listdir(SAMPLES)):
    src = os.path.join(SAMPLES, name)
    kind = formats.kind_of(src)
    check(f'{name} is seen as {kind}', kind is not None)
    for t in formats.targets_for(kind):
        if t.key == 'merge':
            continue
        out = os.path.join(tmp, f'{name}-{t.key}')
        os.makedirs(out)
        job = convert(name, t.key, out)
        if job.state != 'done':
            check(f'{name} -> {t.label}', False, job.error)
            continue
        paths = [p for o in job.outputs for p in files_in(o)]
        video = kind == 'video' and t.key in ('mp4', 'webm', 'mkv', 'mov')
        good = paths and all(is_type(p, t.ext, video=video, audio=True) for p in paths)
        extra = f'{len(paths)} files' if t.many else os.path.basename(paths[0]) if paths else 'nothing written'
        check(f'{name} -> {t.label} [{job.seconds:.1f} s, {extra}]', good, ', '.join(paths))

# Options that change the result.
out = os.path.join(tmp, 'opts')
os.makedirs(out)
job = convert('Holiday Clip.mkv', 'mp4', out, video_size='480', audio='remove')
check('video to 480p without sound', job.state == 'done' and is_type(job.outputs[0], 'mp4', video=True, audio=False),
      job.error)
job = convert('Logo.png', 'jpg', out, image_size='256')
from PIL import Image  # noqa: E402
with Image.open(job.outputs[0]) as im:
    check(f'picture shrunk to 256 px ({im.size})', max(im.size) == 256)
job = convert('Report.pdf', 'png', out, pages='2-3', dpi='96')
pages = files_in(job.outputs[0]) if job.outputs else []
check(f'pages 2-3 only ({[os.path.basename(p) for p in pages]})', len(pages) == 2)
job = convert('Report.pdf', 'png', out, pages='9')
check(f'a page that does not exist is a clear error ({job.error})', job.state == 'failed' and 'No pages' in job.error)
convert('Logo.png', 'png', out)
job = convert('Logo.png', 'png', out)
check('a name that is taken gets a number', job.outputs and os.path.basename(job.outputs[0]) == 'Logo (2).png')

# Several files into one PDF.
out = os.path.join(tmp, 'combine')
os.makedirs(out)
jobs = []
for name, key in (('Logo.png', 'pdf'), ('Sunset.avif', 'pdf')):
    src = os.path.join(SAMPLES, name)
    jobs.append(Job(src, 'image', formats.target('image', key), formats.defaults(), out))
c = Combine(jobs, out, 'Pictures')
for j in jobs:
    run_job(j, lambda j: None)
finish_combine(c)
import subprocess  # noqa: E402
n = subprocess.run(['pdfinfo', c.output], capture_output=True, text=True).stdout if c.output else ''
check(f'two pictures into one PDF ({c.output and os.path.basename(c.output)})',
      c.output and is_type(c.output, 'pdf') and 'Pages:           2' in n and os.listdir(out) == ['Pictures.pdf'],
      c.error or n)

# Cancelling stops the work and leaves nothing behind.
out = os.path.join(tmp, 'cancel')
os.makedirs(out)
src = os.path.join(SAMPLES, 'Holiday Clip.mkv')
job = Job(src, 'video', formats.target('video', 'webm'), formats.defaults(), out)
job.cancel()
run_job(job, lambda j: None)
check('a cancelled job writes nothing', job.state == 'cancelled' and os.listdir(out) == [])

print(f'\nResults in {tmp}')
print('missing on this computer: ' + ('; '.join(engines.missing()) or 'nothing'))
print(f'{len(failures)} failure(s)' if failures else 'all passed')
sys.exit(1 if failures else 0)
