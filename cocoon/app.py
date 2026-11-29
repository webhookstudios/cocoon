import argparse
import os
import sys

import gi

gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')
from gi.repository import Adw, Gio, GLib, Gtk  # noqa: E402

from . import __version__  # noqa: E402

APP_ID = 'io.github.webhookstudios.Cocoon'

SHORTCUTS = [
    ('Converting', [
        ('<Ctrl>o', 'Add files'), ('<Ctrl>Return', 'Convert'), ('Escape', 'Stop converting'),
        ('<Ctrl>l', 'Clear the list'),
    ]),
    ('Window', [('<Ctrl>question', 'Keyboard shortcuts'), ('<Ctrl>q', 'Quit')]),
]

CSS = b"""
.drop-zone { border: 2px dashed alpha(currentColor, 0.18); border-radius: 16px; margin: 18px; }
.drop-zone:drop(active) { border-color: var(--accent-bg-color); background: alpha(var(--accent-bg-color), 0.07); }
.list-page:drop(active) { box-shadow: inset 0 0 0 3px alpha(var(--accent-bg-color), 0.5); }
.group-format { min-width: 150px; }
.file-progress { min-width: 90px; }
.file-progress trough, .file-progress progress { min-height: 6px; border-radius: 3px; }
.state-done { color: var(--success-color); }
.state-failed { color: var(--error-color); }
.bottom-bar { padding: 10px 14px; }
.convert-button { min-width: 140px; }
"""


class CocoonApp(Adw.Application):
    def __init__(self):
        super().__init__(application_id=APP_ID,
                         flags=Gio.ApplicationFlags.HANDLES_COMMAND_LINE | Gio.ApplicationFlags.HANDLES_OPEN)
        self.win = None
        GLib.set_application_name('Cocoon')

    def do_startup(self):
        Adw.Application.do_startup(self)
        from gi.repository import Gdk
        from . import sedge
        from .settings import Settings
        sedge.apply()
        from .sedge import picker
        self.theme_store = picker.FileStore(APP_ID)
        self.theme = picker.ThemeManager(self.theme_store)
        css = Gtk.CssProvider()
        css.load_from_bytes(GLib.Bytes.new(CSS))
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css,
                                                  Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
        theme = Gtk.IconTheme.get_for_display(Gdk.Display.get_default())
        here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        for d in (os.path.join(here, 'data'), '/usr/share/cocoon/icons'):
            if os.path.isdir(d):
                theme.add_search_path(d)
        self.settings = Settings()
        for name, cb in (('shortcuts', self._shortcuts), ('about', self._about), ('quit', lambda *_: self._quit())):
            a = Gio.SimpleAction.new(name, None)
            a.connect('activate', cb)
            self.add_action(a)
        for action, accels in (('app.quit', ['<Ctrl>q']), ('app.shortcuts', ['<Ctrl>question']),
                               ('win.add-files', ['<Ctrl>o']), ('win.convert', ['<Ctrl>Return']),
                               ('win.stop', ['Escape']), ('win.clear', ['<Ctrl>l'])):
            self.set_accels_for_action(action, accels)

    def window(self):
        if not self.win:
            from .ui.window import CocoonWindow
            self.win = CocoonWindow(self)
        return self.win

    def do_activate(self):
        self.window().present()

    def do_open(self, files, n_files, hint):
        win = self.window()
        win.present()
        win.add_paths([f.get_path() for f in files if f.get_path()])

    def do_command_line(self, cmdline):
        parser = argparse.ArgumentParser(prog='cocoon', description='Convert files to other formats.')
        parser.add_argument('--to', metavar='FORMAT', help='the format to convert to, like mp4, pdf or png')
        parser.add_argument('--now', action='store_true', help='start converting straight away')
        parser.add_argument('--version', action='version', version=f'Cocoon {__version__}')
        parser.add_argument('files', nargs='*')
        try:
            args = parser.parse_args(cmdline.get_arguments()[1:])
        except SystemExit as e:
            return e.code or 0
        cwd = cmdline.get_cwd() or os.getcwd()
        paths = []
        for f in args.files:
            if f.startswith('file://'):
                f = Gio.File.new_for_uri(f).get_path() or ''
            if f:
                paths.append(os.path.normpath(os.path.join(cwd, f)))
        self.activate()
        win = self.window()
        if paths:
            win.add_paths(paths, target=args.to, start=args.now)
        return 0

    def _quit(self):
        if self.win:
            self.win.close()
        self.quit()

    def _shortcuts(self, *_):
        dlg = Adw.ShortcutsDialog()
        for title, items in SHORTCUTS:
            sec = Adw.ShortcutsSection(title=title)
            for accel, label in items:
                sec.add(Adw.ShortcutsItem(title=label, accelerator=accel))
            dlg.add(sec)
        dlg.present(self.window())

    def _about(self, *_):
        from .engines import missing
        gaps = missing()
        comments = ('Converts videos, music, pictures, documents, slides, spreadsheets and PDFs to other '
                    'formats, all on this computer.')
        if gaps:
            comments += '\n\nNot available here: ' + ' '.join(gaps)
        about = Adw.AboutDialog(
            application_name='Cocoon', application_icon=APP_ID, version=__version__,
            developer_name='webhookstudios', license_type=Gtk.License.GPL_2_0,
            website='https://webhookstudioapps.netlify.app',
            issue_url='https://github.com/webhookstudios/cocoon/issues',
            comments=comments, copyright='© 2026 webhookstudios')
        about.present(self.window())


def main():
    return CocoonApp().run(sys.argv)
