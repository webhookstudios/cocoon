"""Helpers every engine uses: output names, running tools, cancelling."""
import os
import shutil
import subprocess
import tempfile


class Cancelled(Exception):
    pass


class Failed(Exception):
    """A conversion that couldn't be done. The message is shown to the user as is."""


def cache_dir():
    base = os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache')
    path = os.path.join(base, 'cocoon')
    os.makedirs(path, exist_ok=True)
    return path


def temp_dir(job):
    d = tempfile.mkdtemp(prefix='work-', dir=cache_dir())
    job.temps.append(d)
    return d


def unique_path(folder, stem, ext, taken=()):
    """folder/stem.ext, or 'stem (2).ext' and so on if that is taken."""
    suffix = f'.{ext}' if ext else ''
    path = os.path.join(folder, stem + suffix)
    n = 2
    while os.path.exists(path) or path in taken:
        path = os.path.join(folder, f'{stem} ({n}){suffix}')
        n += 1
    return path


def stem_of(path):
    return os.path.splitext(os.path.basename(path))[0]


def out_folder(job):
    return job.outdir or os.path.dirname(os.path.abspath(job.src))


def out_path(job, ext=None, stem=None):
    """Where a single-file result goes. A job that feeds a combined PDF writes to a temp folder."""
    folder = job.stage_dir or out_folder(job)
    return unique_path(folder, stem or stem_of(job.src), ext or job.target.ext)


def place(job, tmp_path, ext=None, stem=None):
    """Moves a finished temp file to its final name and records it."""
    final = out_path(job, ext, stem)
    shutil.move(tmp_path, final)
    job.outputs.append(final)
    return final


def check(job):
    if job.cancelled:
        raise Cancelled()


def run(job, cmd, timeout=1800, env=None):
    """Runs a tool, polling so a cancel stops it. Raises Failed with the tool's last words."""
    check(job)
    proc = subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            env=env, start_new_session=True)
    job.proc = proc
    waited = 0.0
    try:
        while True:
            try:
                out, _ = proc.communicate(timeout=0.25)
                break
            except subprocess.TimeoutExpired:
                waited += 0.25
                if job.cancelled or waited > timeout:
                    proc.kill()
                    proc.communicate()
                    if job.cancelled:
                        raise Cancelled()
                    raise Failed(f'{os.path.basename(cmd[0])} took too long and was stopped')
    finally:
        job.proc = None
    text = (out or b'').decode('utf-8', 'replace').strip()
    if proc.returncode != 0:
        last = text.splitlines()[-1] if text else f'exit code {proc.returncode}'
        raise Failed(f'{os.path.basename(cmd[0])} failed: {last}')
    return text


def have(tool):
    return shutil.which(tool) is not None
