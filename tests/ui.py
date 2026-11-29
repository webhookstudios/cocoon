#!/usr/bin/python3
"""Drives the real window: adds one file of every kind, picks formats, converts, and checks that
each result is a real file of the right type. Uses throwaway settings folders and a copy of the
samples, so nothing of yours is touched.

    python3 tests/make_samples.py SAMPLES
    python3 tests/ui.py SAMPLES [screenshot-dir]
"""
import os
import shutil
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
tmp = tempfile.mkdtemp(prefix='cocoon-test-')
for var in ('XDG_CONFIG_HOME', 'XDG_STATE_HOME', 'XDG_CACHE_HOME', 'XDG_DATA_HOME'):
    os.environ[var] = os.path.join(tmp, var.lower())

import gi  # noqa: E402

gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')
from gi.repository import Gio, GLib, Gtk  # noqa: E402

from cocoon.app import CocoonApp  # noqa: E402
from filetypes import is_type  # noqa: E402

SHOTS = sys.argv[2] if len(sys.argv) > 2 else None
# Screenshots show the folder name, so the copy lives in a folder with a plain name.
WORK = os.path.join(tmp, 'Trip Files')
shutil.copytree(os.path.abspath(sys.argv[1]), WORK)
SAMPLES = sorted(os.path.join(WORK, f) for f in os.listdir(WORK))
failures = []
steps = []
app = CocoonApp()
app.set_flags(app.get_flags() | Gio.ApplicationFlags.NON_UNIQUE)


def check(what, ok):
    print(('ok   ' if ok else 'FAIL ') + what, flush=True)
    if not ok:
        failures.append(what)


def shot(name, widget=None, tries=4):
    if not SHOTS:
        return
    w = widget or app.win
    width, height = w.get_width(), w.get_height()
    snap = Gtk.Snapshot()
    Gtk.WidgetPaintable.new(w).snapshot(snap, width, height)
    node = snap.to_node()
    if node is None:
        if tries:
            GLib.timeout_add(250, lambda: shot(name, widget, tries - 1) and False)
        return
    tex = app.win.get_renderer().render_texture(node, None)
    tex.save_to_png(os.path.join(SHOTS, name + '.png'))
    print('shot ' + name, flush=True)


def step(delay):
    def deco(fn):
        steps.append((delay, fn))
        return fn
    return deco


def wait_idle(timeout=240):
    """A step that repeats until the window has finished converting."""
    start = time.time()

    def fn():
        if app.win.running and time.time() - start < timeout:
            return 'again'
        check('conversion finished in time', not app.win.running)
    return fn


def item(name):
    return app.win.items[os.path.join(WORK, name)]


@step(800)
def empty_state():
    win = app.win
    check('starts on the drop zone', win.stack.get_visible_child_name() == 'empty')
    check('Convert is off with nothing added', not win.lookup_action('convert').get_enabled())
    check('clear button tooltip says what to do first', 'add files first' in win.clear_btn.get_tooltip_text())
    shot('01-empty')


@step(300)
def add_everything():
    win = app.win
    junk = os.path.join(tmp, 'notes.xyz123')
    open(junk, 'wb').write(b'\x00\x01 not a known kind')
    win.add_paths(SAMPLES + [junk])
    check(f'seven groups ({sorted(win.groups)})', len(win.groups) == 7)
    check('unknown file left out', junk not in win.items)
    check('nine files listed', len(win.items) == 9)
    order = []
    child = win.groups_box.get_first_child()
    while child:
        order.append(next(g.kind for g in win.groups.values() if g.widget is child))
        child = child.get_next_sibling()
    check(f'groups in the usual order ({order})',
          order == ['video', 'audio', 'image', 'document', 'presentation', 'spreadsheet', 'pdf'])
    check('the song does not default to its own format', win.groups['audio'].target.key != 'mp3')


@step(1500)
def pick_formats():
    win = app.win
    for kind, key in (('video', 'mp4'), ('audio', 'opus'), ('image', 'webp'), ('document', 'pdf'),
                      ('presentation', 'pptx'), ('spreadsheet', 'csv'), ('pdf', 'png')):
        g = win.groups[kind]
        g.dropdown.set_selected([t.key for t in g.targets].index(key))
        check(f'{kind} set to {key}', g.target.key == key)
    check('remembered for next time', app.settings['targets'].get('audio') == 'opus')


@step(2500)
def details():
    sub = item('Holiday Clip.mkv').row.get_subtitle()
    check(f'video row shows length and size ({sub})', '0:07' in sub and '640×360' in sub)
    sub = item('Sunset.avif').row.get_subtitle()
    check(f'picture row shows its size ({sub})', '800×500' in sub)
    win = app.win
    check('options greyed for a format with none, and says so',
          not win.groups['document'].opt_button.get_sensitive()
          and 'no options' in win.groups['document'].opt_button.get_tooltip_text())
    shot('02-list')


@step(400)
def options_popover():
    g = app.win.groups['image']
    g.opt_button.popup()


@step(600)
def options_shot():
    g = app.win.groups['image']
    pop = g.popover
    rows = []
    child = pop.get_child().get_last_child().get_first_child() if pop.get_child() else None
    while child:
        rows.append(child.get_title())
        child = child.get_next_sibling()
    check(f'WebP options are quality and size ({rows})', rows == ['Quality', 'Picture size'])
    shot('03-options', pop)
    g.opt_button.popdown()


@step(300)
def convert_all():
    app.win.activate_action('win.convert')
    check('Stop shows while converting', app.win.stop_btn.get_visible())


@step(700)
def during():
    g = app.win.groups['video']
    check('format and options are locked while converting',
          not g.dropdown.get_sensitive() and not g.opt_button.get_sensitive())
    shot('04-converting')


steps.append((300, wait_idle()))


@step(300)
def results():
    win = app.win
    want = {'Holiday Clip.mkv': 'mp4', 'Morning Song.mp3': 'opus', 'Logo.png': 'webp', 'Sunset.avif': 'webp',
            'Leaf Drawing.svg': 'webp', 'Notes.docx': 'pdf', 'Slides.odp': 'pptx', 'Budget.xlsx': 'csv'}
    for name, ext in want.items():
        it = item(name)
        outs = it.job.outputs if it.job else []
        check(f'{name} -> {ext}: {it.state}, {[os.path.basename(o) for o in outs]} {it.job.error if it.job else ""}',
              it.state == 'done' and len(outs) == 1 and outs[0].endswith('.' + ext)
              and os.path.dirname(outs[0]) == WORK and is_type(outs[0], ext))
    pdf = item('Report.pdf')
    folder = pdf.job.outputs[0] if pdf.job and pdf.job.outputs else ''
    pages = sorted(os.listdir(folder)) if os.path.isdir(folder) else []
    check(f'PDF pages became pictures in a folder ({pages})',
          len(pages) == 3 and all(is_type(os.path.join(folder, p), 'png') for p in pages))
    check('Convert is off when everything is done', not win.lookup_action('convert').get_enabled())
    check('done row says where it went', item('Logo.png').row.get_subtitle().startswith('Saved as Logo.webp'))
    shot('05-done')


@step(300)
def change_format_resets():
    win = app.win
    g = win.groups['image']
    g.dropdown.set_selected([t.key for t in g.targets].index('pdf'))
    check('a new format makes the group ready again', all(i.state == 'waiting' for i in g.items))
    g.opts['combine'] = True
    for kind in list(win.groups):
        if kind != 'image':
            for it in list(win.groups[kind].items):
                win.remove_item(it)
    check('only pictures left', list(win.groups) == ['image'])
    win.activate_action('win.convert')


steps.append((300, wait_idle()))


@step(300)
def combined():
    win = app.win
    out = os.path.join(WORK, 'Pictures.pdf')
    import subprocess
    info = subprocess.run(['pdfinfo', out], capture_output=True, text=True).stdout if os.path.exists(out) else ''
    check('three pictures joined into Pictures.pdf with 3 pages', is_type(out, 'pdf') and 'Pages:           3' in info)
    check('no loose single-picture PDFs left behind',
          not any(os.path.exists(os.path.join(WORK, n)) for n in ('Logo.pdf', 'Sunset.pdf', 'Leaf Drawing.pdf')))
    win._clear()
    check('cleared back to the drop zone', win.stack.get_visible_child_name() == 'empty')


@step(300)
def command_line_style():
    # What the Files menu does: cocoon --to mp3 --now FILE
    outdir = os.path.join(tmp, 'Converted')
    os.makedirs(outdir)
    app.win.set_outdir(outdir)
    app.win.add_paths([os.path.join(WORK, 'Holiday Clip.mkv')], target='mp3', start=True)


steps.append((600, wait_idle()))


@step(300)
def command_line_result():
    it = item('Holiday Clip.mkv')
    out = os.path.join(tmp, 'Converted', 'Holiday Clip.mp3')
    check('--to mp3 --now converted into the chosen folder', it.state == 'done' and is_type(out, 'mp3'))
    app.win._clear()
    app.win.set_outdir('')


@step(300)
def stop_midway():
    win = app.win
    win.add_paths([os.path.join(WORK, 'Holiday Clip.mkv')], target='webm')
    win.groups['video'].opts['video_size'] = 'original'
    win.activate_action('win.convert')
    GLib.timeout_add(150, lambda: (win.activate_action('win.stop'), False)[1])


steps.append((300, wait_idle()))


@step(300)
def stopped():
    it = item('Holiday Clip.mkv')
    check(f'Stop leaves the file stopped and writes nothing ({it.state})',
          it.state == 'cancelled' and not os.path.exists(os.path.join(WORK, 'Holiday Clip.webm')))
    check('Convert is back on after stopping', app.win.lookup_action('convert').get_enabled())


def run_steps(i=0):
    if i >= len(steps):
        print(f'\n{len(failures)} failure(s)' if failures else '\nall passed', flush=True)
        app.quit()
        return False
    delay, fn = steps[i]

    def go():
        try:
            again = fn()
        except Exception as e:
            import traceback
            traceback.print_exc()
            check(f'{fn.__name__} raised {e!r}', False)
            again = None
        run_steps(i if again == 'again' else i + 1)
        return False
    GLib.timeout_add(delay, go)
    return False


def on_activate(*_):
    win = app.window()
    win.set_default_size(820, 760)
    win.present()
    GLib.timeout_add(500, run_steps)


app.connect('activate', on_activate)
app.run([sys.argv[0]])
sys.exit(1 if failures else 0)
