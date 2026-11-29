"""Runs conversions on background threads and reports back on the main loop."""
import os
import shutil
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor

from gi.repository import GLib

from . import engines
from .engines.common import Cancelled, Failed, cache_dir, unique_path


class Job:
    def __init__(self, src, kind, target, opts, outdir=None):
        self.src = src
        self.kind = kind
        self.target = target
        self.opts = dict(opts)
        self.outdir = outdir
        self.stage_dir = None
        self.state = 'waiting'  # waiting, running, done, failed, cancelled
        self.progress = 0.0     # None while the engine can't tell
        self.outputs = []
        self.extras = []
        self.temps = []
        self.error = ''
        self.note = ''
        self.cancelled = False
        self.proc = None

    def cancel(self):
        self.cancelled = True
        p = self.proc
        if p is not None:
            try:
                p.kill()
            except Exception:
                pass


class Combine:
    """Jobs whose PDFs are joined into one file at the end."""
    def __init__(self, jobs, folder, stem='Combined'):
        self.jobs = jobs
        self.folder = folder
        self.stem = stem
        self.stage = tempfile.mkdtemp(prefix='combine-', dir=cache_dir())
        self.output = None
        self.error = ''
        for j in jobs:
            j.stage_dir = self.stage


def run_job(job, update):
    job.state = 'running'
    update(job)

    def report(fraction):
        job.progress = fraction
        update(job)
    try:
        engines.convert(job, report)
        job.state = 'done'
        job.progress = 1.0
    except Cancelled:
        job.state = 'cancelled'
        remove_outputs(job)
    except Failed as e:
        job.state = 'failed'
        job.error = str(e)
        remove_outputs(job)
    except Exception as e:  # An engine bug must not take the window down.
        job.state = 'failed'
        job.error = f'Something went wrong: {e}'
        remove_outputs(job)
    update(job)


def remove_outputs(job):
    for p in job.outputs + job.extras:
        if os.path.isdir(p):
            shutil.rmtree(p, ignore_errors=True)
        elif os.path.exists(p):
            os.remove(p)
    job.outputs.clear()
    job.extras.clear()


def finish_combine(c):
    parts = [p for j in c.jobs if j.state == 'done' for p in j.outputs if p.endswith('.pdf')]
    try:
        if not parts:
            c.error = 'Nothing to combine'
            return
        dest = unique_path(c.folder, c.stem, 'pdf')
        if len(parts) == 1:
            shutil.move(parts[0], dest)
        else:
            from .engines.pdf import unite
            unite(parts, dest)
        c.output = dest
        for j in c.jobs:
            if j.state == 'done':
                j.outputs = [dest]
    except Failed as e:
        c.error = str(e)
    finally:
        shutil.rmtree(c.stage, ignore_errors=True)


class Runner:
    def __init__(self, workers=2):
        self.workers = workers
        self.jobs = []
        self.busy = False

    def start(self, jobs, combines, on_update, on_finished):
        """on_update(job) and on_finished(jobs, combines) are called on the main loop."""
        self.jobs = list(jobs)
        self.busy = True

        def update(job):
            GLib.idle_add(lambda: (on_update(job), False)[1])

        def work():
            with ThreadPoolExecutor(max_workers=self.workers) as pool:
                for job in self.jobs:
                    pool.submit(run_job, job, update)
            for c in combines:
                finish_combine(c)
            self.busy = False
            GLib.idle_add(lambda: (on_finished(self.jobs, combines), False)[1])

        threading.Thread(target=work, daemon=True).start()

    def cancel(self):
        for j in self.jobs:
            if j.state in ('waiting', 'running'):
                j.cancel()
