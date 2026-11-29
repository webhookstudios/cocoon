#!/usr/bin/python3
"""Checks the shared Sedge theme picker in the real window: Sedge, Ember (dark), Sky (light) and a
custom accent. Uses throwaway settings folders.

    python3 tests/themes.py SAMPLES [screenshot-dir]
"""
import os
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
tmp = tempfile.mkdtemp(prefix='cocoon-themes-')
for var in ('XDG_CONFIG_HOME', 'XDG_STATE_HOME', 'XDG_CACHE_HOME', 'XDG_DATA_HOME'):
    os.environ[var] = os.path.join(tmp, var.lower())

import gi  # noqa: E402

gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')
from gi.repository import Adw, Gio, GLib, Gtk  # noqa: E402

from cocoon.app import CocoonApp  # noqa: E402

SAMPLES = os.path.abspath(sys.argv[1])
SHOTS = sys.argv[2] if len(sys.argv) > 2 else None
failures = []
app = CocoonApp()
app.set_flags(app.get_flags() | Gio.ApplicationFlags.NON_UNIQUE)


def check(what, ok):
    print(('ok   ' if ok else 'FAIL ') + what, flush=True)
    if not ok:
        failures.append(what)


def shot(name, widget=None):
    if not SHOTS:
        return
    w = widget or app.win
    snap = Gtk.Snapshot()
    Gtk.WidgetPaintable.new(w).snapshot(snap, w.get_width(), w.get_height())
    node = snap.to_node()
    if node is None:
        print('no picture for ' + name)
        return
    app.win.get_renderer().render_texture(node, None).save_to_png(os.path.join(SHOTS, name + '.png'))
    print('shot ' + name, flush=True)


def choose(theme, accent=''):
    s = app.theme_store
    s.set('theme', theme)
    s.set('accent', accent)


CASES = [
    ('sedge', '', None, 'theme-sedge'),
    ('ember', '', True, 'theme-ember'),
    ('sky', '', False, 'theme-sky'),
    ('sky', '#c2410c', False, 'theme-sky-accent'),
]


def run(i=0):
    if i == 0:
        app.win.add_paths([os.path.join(SAMPLES, n) for n in ('Holiday Clip.mkv', 'Logo.png', 'Notes.docx')])
        check('picker is in the main menu', app.win.theme_picker.get_parent() is not None)
    if i >= len(CASES):
        app.win.menu_btn.popup()
        GLib.timeout_add(1500, menu_shot)
        return False
    theme, accent, dark, name = CASES[i]
    choose(theme, accent)

    def later():
        style = Adw.StyleManager.get_default()
        pal = app.theme.palette()
        if dark is not None:
            check(f'{theme} is {"dark" if dark else "light"}', style.get_dark() == dark)
        if accent:
            check(f'custom accent used ({pal["accent_bg"]})', pal['accent_bg'].lower() == accent)
        check(f'{theme} chosen', app.theme_store.get('theme') == theme)
        shot(name)
        run(i + 1)
        return False
    GLib.timeout_add(1500, later)  # two painted frames before the shot
    return False


def menu_shot():
    pop = app.win.menu_btn.get_popover()
    check('menu opens with the picker', pop.get_visible())
    path = app.theme_store.path
    check('choice saved to theme.json', os.path.exists(path) and 'sky' in open(path).read())
    shot('theme-menu', pop)
    app.win.menu_btn.popdown()
    choose('sedge')
    print(f'\n{len(failures)} failure(s)' if failures else '\nall passed', flush=True)
    app.quit()
    return False


def on_activate(*_):
    win = app.window()
    win.set_default_size(820, 640)
    win.present()
    GLib.timeout_add(800, run)


app.connect('activate', on_activate)
app.run([sys.argv[0]])
sys.exit(1 if failures else 0)
