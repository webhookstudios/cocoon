"""The main window: a drop zone, then the files grouped by kind, each group with its own
output format and options, and a Convert button."""
import os
import threading

import gi

gi.require_version('Gtk', '4.0')
gi.require_version('Adw', '1')
from gi.repository import Adw, Gdk, Gio, GLib, GObject, Gtk  # noqa: E402

from .. import engines, formats  # noqa: E402
from ..jobs import Combine, Job, Runner  # noqa: E402

APP_ID = 'io.github.webhookstudios.Cocoon'


def ext_label(path):
    ext = os.path.splitext(path)[1].lstrip('.').upper()
    return ext or 'File'


class FileItem:
    def __init__(self, path, kind):
        self.path = path
        self.kind = kind
        self.job = None
        self.state = 'waiting'
        try:
            self.size = os.path.getsize(path)
        except OSError:
            self.size = 0
        self.info = ''
        self.row = None


class Group:
    """One kind of file: its rows, chosen format and options."""
    def __init__(self, win, kind):
        self.win = win
        self.kind = kind
        self.items = []
        s = win.settings
        self.opts = dict(s['options'])
        self.targets = formats.targets_for(kind)
        key = s['targets'].get(kind)
        self.target = formats.target(kind, key) if key else None
        self.chosen = self.target is not None

        title, _icon = formats.KINDS[kind]
        self.widget = Adw.PreferencesGroup(title=title)
        suffix = Gtk.Box(spacing=6, valign=Gtk.Align.CENTER)
        to = Gtk.Label(label='to')
        to.add_css_class('dim-label')
        self.dropdown = Gtk.DropDown.new_from_strings([t.label for t in self.targets])
        self.dropdown.add_css_class('group-format')
        self.dropdown.set_tooltip_text(f'What to turn the {title.lower()} into')
        self.dropdown.update_property([Gtk.AccessibleProperty.LABEL], [f'Format for {title.lower()}'])
        self.opt_button = Gtk.MenuButton(icon_name='preferences-other-symbolic', valign=Gtk.Align.CENTER)
        self.opt_button.add_css_class('flat')
        self.popover = Gtk.Popover()
        self.opt_button.set_popover(self.popover)
        self.popover.connect('show', lambda *_: self._fill_options())
        suffix.append(to)
        suffix.append(self.dropdown)
        suffix.append(self.opt_button)
        self.widget.set_header_suffix(suffix)
        self.dropdown.connect('notify::selected', self._on_target)

    def first_item_path(self):
        return self.items[0].path if self.items else None

    def settle_target(self):
        """Before the user picks: the remembered format, or the first one that changes something."""
        if self.target is None:
            self.target = formats.default_target(self.kind, self.first_item_path())
        idx = self.targets.index(self.target)
        if self.dropdown.get_selected() != idx:
            self.dropdown.set_selected(idx)
        self._update_option_button()

    def set_target(self, key):
        t = formats.target(self.kind, key)
        if t:
            self.target = t
            self.chosen = True
            self.dropdown.set_selected(self.targets.index(t))

    def _on_target(self, dd, _p):
        i = dd.get_selected()
        if i == Gtk.INVALID_LIST_POSITION or i >= len(self.targets):
            return
        t = self.targets[i]
        if t is self.target:
            return
        self.target = t
        self.chosen = True
        self.win.remember_target(self.kind, t.key)
        self._update_option_button()
        self.win.reset_group(self)

    def _update_option_button(self):
        t = self.target
        opts = [o for o in t.options if o != 'combine' or len(self.items) > 1] if t else []
        self.opt_button.set_sensitive(bool(opts))
        if opts:
            self.opt_button.set_tooltip_text(f'Options for {t.label}')
        else:
            self.opt_button.set_tooltip_text(f'{t.label} has no options' if t else 'Options')

    def _fill_options(self):
        box = Gtk.ListBox(selection_mode=Gtk.SelectionMode.NONE, width_request=340)
        box.add_css_class('boxed-list')
        for key in self.target.options:
            label, choices = formats.OPTIONS[key]
            if key == 'combine':
                if len(self.items) < 2:
                    continue
                row = Adw.SwitchRow(title=label, subtitle='One file, in the order of the list',
                                    active=bool(self.opts.get(key)))
                row.connect('notify::active', lambda r, _p, k=key: self._set_opt(k, r.get_active()))
            elif choices is None:
                row = Adw.EntryRow(title=f'{label} (empty means all, or like 1-3, 5)', text=self.opts.get(key, ''))
                row.connect('changed', lambda r, k=key: self._set_opt(k, r.get_text()))
            else:
                values = [v for v, _l in choices]
                row = Adw.ComboRow(title=label, model=Gtk.StringList.new([lbl for _v, lbl in choices]))
                cur = self.opts.get(key, values[0])
                row.set_selected(values.index(cur) if cur in values else 0)
                row.connect('notify::selected',
                            lambda r, _p, k=key, vs=values: self._set_opt(k, vs[r.get_selected()]))
            box.append(row)
        wrap = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8, margin_top=6, margin_bottom=6,
                       margin_start=6, margin_end=6)
        head = Gtk.Label(label=f'{self.target.label} options', xalign=0)
        head.add_css_class('heading')
        wrap.append(head)
        wrap.append(box)
        self.popover.set_child(wrap)

    def _set_opt(self, key, value):
        if self.opts.get(key) == value:
            return
        self.opts[key] = value
        self.win.remember_option(key, value)
        self.win.reset_group(self)


class CocoonWindow(Adw.ApplicationWindow):
    def __init__(self, app):
        super().__init__(application=app, title='Cocoon')
        self.app = app
        self.settings = app.settings
        self.set_default_size(self.settings['width'], self.settings['height'])
        self.set_size_request(360, 360)
        self.groups = {}
        self.items = {}
        self.runner = Runner()
        self.running = False
        self._build()
        self._actions()
        self._refresh()
        self.connect('close-request', self._on_close)

    # ---- building ------------------------------------------------------------------------

    def _build(self):
        header = Adw.HeaderBar()
        self.add_btn = Gtk.Button(icon_name='list-add-symbolic', action_name='win.add-files')
        self.folder_btn = Gtk.Button(icon_name='folder-symbolic', action_name='win.choose-folder')
        header.pack_start(self.add_btn)
        header.pack_start(self.folder_btn)
        menu = Gio.Menu()
        where = Gio.Menu()
        where.append('Save Next to the Originals', 'win.save-beside')
        where.append('Choose a Folder for Results…', 'win.choose-folder')
        menu.append_section(None, where)
        tools = Gio.Menu()
        tools.append('Clear the List', 'win.clear')
        menu.append_section(None, tools)
        info = Gio.Menu()
        info.append('Keyboard Shortcuts', 'app.shortcuts')
        info.append('About Cocoon', 'app.about')
        menu.append_section(None, info)
        self.menu_btn = Gtk.MenuButton(icon_name='open-menu-symbolic', menu_model=menu, tooltip_text='Main menu')
        header.pack_end(self.menu_btn)
        from ..sedge import picker
        self.theme_picker = picker.add_to_menu(self.menu_btn, self.app.theme_store)
        self.clear_btn = Gtk.Button(icon_name='edit-clear-all-symbolic', action_name='win.clear')
        header.pack_end(self.clear_btn)

        # Empty: a big drop zone.
        empty = Adw.StatusPage(icon_name=APP_ID, title='Drop files to convert',
                               description='Videos, music, pictures, documents, slides, spreadsheets and PDFs. '
                                           'Mix them as you like.')
        pick = Gtk.Button(label='Choose Files…', halign=Gtk.Align.CENTER, action_name='win.add-files')
        pick.add_css_class('pill')
        pick.add_css_class('suggested-action')
        empty.set_child(pick)
        empty.add_css_class('drop-zone')
        self.empty = empty

        # Files: groups in a clamp.
        self.groups_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=24, margin_top=18, margin_bottom=18,
                                  margin_start=12, margin_end=12)
        clamp = Adw.Clamp(maximum_size=760, child=self.groups_box)
        self.scroller = Gtk.ScrolledWindow(child=clamp, vexpand=True, hscrollbar_policy=Gtk.PolicyType.NEVER)
        self.scroller.add_css_class('list-page')

        self.stack = Gtk.Stack(transition_type=Gtk.StackTransitionType.CROSSFADE)
        self.stack.add_named(self.empty, 'empty')
        self.stack.add_named(self.scroller, 'list')

        # Bottom: summary and Convert.
        bar = Gtk.Box(spacing=12)
        bar.add_css_class('bottom-bar')
        self.summary = Gtk.Label(xalign=0, hexpand=True, ellipsize=3, lines=2, wrap=True)
        self.summary.add_css_class('dim-label')
        self.convert_btn = Gtk.Button(label='Convert', action_name='win.convert')
        self.convert_btn.add_css_class('pill')
        self.convert_btn.add_css_class('suggested-action')
        self.convert_btn.add_css_class('convert-button')
        self.stop_btn = Gtk.Button(label='Stop', action_name='win.stop', visible=False)
        self.stop_btn.add_css_class('pill')
        self.stop_btn.add_css_class('destructive-action')
        self.stop_btn.add_css_class('convert-button')
        bar.append(self.summary)
        bar.append(self.stop_btn)
        bar.append(self.convert_btn)
        self.bottom = bar

        view = Adw.ToolbarView(content=self.stack)
        view.add_top_bar(header)
        view.add_bottom_bar(bar)
        self.toasts = Adw.ToastOverlay(child=view)
        self.set_content(self.toasts)

        drop = Gtk.DropTarget.new(Gdk.FileList, Gdk.DragAction.COPY)
        drop.connect('drop', self._on_drop)
        self.stack.add_controller(drop)

    def _actions(self):
        for name, cb in (('add-files', self._pick_files), ('choose-folder', self._pick_folder),
                         ('save-beside', self._save_beside), ('clear', self._clear),
                         ('convert', self._convert), ('stop', self._stop)):
            a = Gio.SimpleAction.new(name, None)
            a.connect('activate', lambda _a, _p, f=cb: f())
            self.add_action(a)

    def _action(self, name):
        return self.lookup_action(name)

    # ---- adding files --------------------------------------------------------------------

    def _on_drop(self, _target, value, _x, _y):
        if self.running:
            self.toast('Wait for this round to finish, then drop more')
            return False
        self.add_paths([f.get_path() for f in value.get_files() if f.get_path()])
        return True

    def _pick_files(self):
        if self.running:
            return
        dlg = Gtk.FileDialog(title='Add Files to Convert')
        dlg.open_multiple(self, None, self._picked)

    def _picked(self, dlg, res):
        try:
            files = dlg.open_multiple_finish(res)
        except GLib.Error:
            return
        self.add_paths([f.get_path() for f in files if f.get_path()])

    def add_paths(self, paths, target=None, start=False):
        if self.running:
            self.toast('Wait for this round to finish, then add more')
            return
        expanded = []
        for p in paths:
            if os.path.isdir(p):
                for name in sorted(os.listdir(p)):
                    full = os.path.join(p, name)
                    if os.path.isfile(full) and not name.startswith('.'):
                        expanded.append(full)
            elif os.path.isfile(p):
                expanded.append(p)
        skipped = []
        added = []
        for p in expanded:
            if p in self.items:
                continue
            kind = formats.kind_of(p)
            if not kind:
                skipped.append(os.path.basename(p))
                continue
            item = FileItem(p, kind)
            group = self.groups.get(kind) or self._new_group(kind)
            group.items.append(item)
            self.items[p] = item
            item.row = self._make_row(item, group)
            group.widget.add(item.row)
            added.append(item)
        for g in self.groups.values():
            g.settle_target()
        if target:
            used = [g for g in self.groups.values() if formats.target(g.kind, target)]
            for g in used:
                g.set_target(target)
            if not used:
                self.toast(f'These files can’t become {target.upper()}')
                start = False
        if skipped:
            names = ', '.join(skipped[:3]) + (f' and {len(skipped) - 3} more' if len(skipped) > 3 else '')
            self.toast(f'Can’t convert {names}')
        self._refresh()
        if added:
            threading.Thread(target=self._describe, args=(added,), daemon=True).start()
        if start and added:
            GLib.idle_add(lambda: (self._convert(), False)[1])

    def _new_group(self, kind):
        g = Group(self, kind)
        self.groups[kind] = g
        # Keep groups in the usual order: videos, music, pictures, documents...
        order = formats.ORDER
        child = self.groups_box.get_first_child()
        before = None
        while child is not None:
            other = next((x for x in self.groups.values() if x.widget is child), None)
            if other and order.index(other.kind) > order.index(kind):
                before = child
                break
            child = child.get_next_sibling()
        if before is None:
            self.groups_box.append(g.widget)
        else:
            self.groups_box.insert_child_after(g.widget, before.get_prev_sibling())
        return g

    def _describe(self, items):
        # Pictures are quick; videos and songs take a moment each, so they go last.
        for item in sorted(items, key=lambda i: i.kind != 'image'):
            info = engines.describe(item.kind, item.path)
            if info:
                item.info = info
                GLib.idle_add(lambda it=item: (self._subtitle(it), False)[1])

    def _make_row(self, item, group):
        row = Adw.ActionRow(title=GLib.markup_escape_text(os.path.basename(item.path)))
        row.set_title_lines(1)
        icon = Gtk.Image(icon_name=formats.KINDS[item.kind][1])
        row.add_prefix(icon)
        row.state_stack = Gtk.Stack(transition_type=Gtk.StackTransitionType.CROSSFADE, hhomogeneous=False,
                                    interpolate_size=True, valign=Gtk.Align.CENTER)
        remove = Gtk.Button(icon_name='window-close-symbolic', tooltip_text='Remove from the list',
                            valign=Gtk.Align.CENTER)
        remove.add_css_class('flat')
        remove.add_css_class('circular')
        remove.connect('clicked', lambda *_: self.remove_item(item))
        row.state_stack.add_named(remove, 'waiting')

        prog = Gtk.Box(spacing=8, valign=Gtk.Align.CENTER)
        row.bar = Gtk.ProgressBar(valign=Gtk.Align.CENTER)
        row.bar.add_css_class('file-progress')
        row.pct = Gtk.Label(width_chars=4, xalign=1)
        row.pct.add_css_class('caption')
        row.pct.add_css_class('numeric')
        prog.append(row.bar)
        prog.append(row.pct)
        row.state_stack.add_named(prog, 'running')

        done = Gtk.Box(spacing=2)
        ok = Gtk.Image(icon_name='object-select-symbolic', tooltip_text='Converted')
        ok.add_css_class('state-done')
        open_btn = Gtk.Button(icon_name='document-open-symbolic', tooltip_text='Open the result')
        show_btn = Gtk.Button(icon_name='folder-open-symbolic', tooltip_text='Show in folder')
        for b in (open_btn, show_btn):
            b.add_css_class('flat')
            b.add_css_class('circular')
        open_btn.connect('clicked', lambda *_: self.open_result(item))
        show_btn.connect('clicked', lambda *_: self.show_result(item))
        done.append(ok)
        done.append(open_btn)
        done.append(show_btn)
        row.open_btn = open_btn
        row.state_stack.add_named(done, 'done')

        failed = Gtk.Box(spacing=2)
        row.err = Gtk.Image(icon_name='dialog-error-symbolic')
        row.err.add_css_class('state-failed')
        again = Gtk.Button(icon_name='window-close-symbolic', tooltip_text='Remove from the list')
        again.add_css_class('flat')
        again.add_css_class('circular')
        again.connect('clicked', lambda *_: self.remove_item(item))
        failed.append(row.err)
        failed.append(again)
        row.state_stack.add_named(failed, 'failed')
        row.state_stack.add_named(Gtk.Label(label='Stopped', css_classes=['dim-label', 'caption']), 'cancelled')
        row.add_suffix(row.state_stack)
        item.row = row
        self._subtitle(item)
        return row

    def _subtitle(self, item):
        row = item.row
        if row is None:
            return
        parts = [ext_label(item.path)]
        if item.info:
            parts.append(item.info)
        if item.size:
            parts.append(formats.human_size(item.size))
        text = ' · '.join(parts)
        j = item.job
        if item.state == 'done' and j and j.outputs:
            outs = j.outputs
            first = outs[0]
            if os.path.isdir(first):
                n = len(os.listdir(first))
                text = f'Saved {n} pictures in “{os.path.basename(first)}”'
            else:
                size = os.path.getsize(first) if os.path.exists(first) else 0
                text = f'Saved as {os.path.basename(first)} · {formats.human_size(size)}'
            if j.note:
                text += f' · {j.note}'
        elif item.state == 'failed' and j:
            text = j.error
        row.set_subtitle(GLib.markup_escape_text(text))
        row.set_subtitle_lines(2)

    def remove_item(self, item):
        if self.running:
            return
        g = self.groups[item.kind]
        g.items.remove(item)
        g.widget.remove(item.row)
        del self.items[item.path]
        if not g.items:
            self.groups_box.remove(g.widget)
            del self.groups[item.kind]
        else:
            g._update_option_button()
        self._refresh()

    def _clear(self):
        if self.running:
            return
        for g in list(self.groups.values()):
            self.groups_box.remove(g.widget)
        self.groups.clear()
        self.items.clear()
        self._refresh()

    # ---- settings ------------------------------------------------------------------------

    def remember_target(self, kind, key):
        t = dict(self.settings['targets'])
        t[kind] = key
        self.settings.set('targets', t)

    def remember_option(self, key, value):
        o = dict(self.settings['options'])
        o[key] = value
        self.settings.set('options', o)

    def reset_group(self, group):
        """A new format or option makes finished rows in that group ready to go again."""
        for item in group.items:
            if item.state in ('done', 'failed', 'cancelled'):
                item.state = 'waiting'
                item.job = None
                self._show_state(item)
        self._refresh()

    def _pick_folder(self):
        if self.running:
            return
        dlg = Gtk.FileDialog(title='Save Results In')
        if self.settings['outdir'] and os.path.isdir(self.settings['outdir']):
            dlg.set_initial_folder(Gio.File.new_for_path(self.settings['outdir']))
        dlg.select_folder(self, None, self._folder_picked)

    def _folder_picked(self, dlg, res):
        try:
            f = dlg.select_folder_finish(res)
        except GLib.Error:
            return
        if f and f.get_path():
            self.set_outdir(f.get_path())

    def _save_beside(self):
        self.set_outdir('')

    def set_outdir(self, path):
        self.settings.set('outdir', path)
        self._refresh()
        self.toast(f'Results go to {self._outdir_name()}')

    def _outdir_name(self):
        d = self.settings['outdir']
        if not d:
            return 'the same folder as each original'
        home = os.path.expanduser('~')
        return '~' + d[len(home):] if d.startswith(home) else d

    # ---- converting ----------------------------------------------------------------------

    def _convert(self):
        if self.running:
            return
        outdir = self.settings['outdir'] or None
        if outdir and not os.path.isdir(outdir):
            self.toast('The results folder is gone. Pick another one, or save next to the originals')
            return
        jobs, combines = [], []
        for g in self._ordered_groups():
            todo = [i for i in g.items if i.state in ('waiting', 'failed', 'cancelled')]
            if not todo:
                continue
            group_jobs = []
            for item in todo:
                item.job = Job(item.path, g.kind, g.target, g.opts, outdir)
                item.state = 'waiting'
                group_jobs.append(item.job)
            jobs += group_jobs
            if g.target.key == 'merge' or (g.target.ext == 'pdf' and 'combine' in g.target.options
                                           and g.opts.get('combine') and len(g.items) > 1):
                folder = outdir or os.path.dirname(g.items[0].path)
                stem = {'pdf': 'Combined', 'image': 'Pictures', 'document': 'Documents',
                        'presentation': 'Slides', 'spreadsheet': 'Spreadsheets'}[g.kind]
                combines.append(Combine(group_jobs, folder, stem))
        if not jobs:
            self.toast('Everything here is already converted')
            return
        self.running = True
        self._jobs_index = {id(i.job): i for i in self.items.values() if i.job}
        for j in jobs:
            self._on_update(j)
        self._refresh()
        self.runner.start(jobs, combines, self._on_update, self._on_finished)

    def _stop(self):
        if self.running:
            self.runner.cancel()

    def _on_update(self, job):
        item = self._jobs_index.get(id(job))
        if not item:
            return
        item.state = job.state if job.state != 'waiting' else 'queued'
        self._show_state(item)

    def _show_state(self, item):
        row = item.row
        if row is None:
            return
        j = item.job
        state = item.state
        if state in ('queued', 'running'):
            row.state_stack.set_visible_child_name('running')
            if state == 'queued' or j is None:
                row.bar.set_fraction(0)
                row.pct.set_text('')
                row.bar.set_tooltip_text('Waiting its turn')
            elif j.progress is None:
                row.bar.pulse()
                row.pct.set_text('')
                row.bar.set_tooltip_text('Converting')
            else:
                row.bar.set_fraction(j.progress)
                row.pct.set_text(f'{int(j.progress * 100)}%')
                row.bar.set_tooltip_text('Converting')
            if j and j.progress is None and state == 'running' and not getattr(row, 'pulsing', 0):
                row.pulsing = GLib.timeout_add(120, self._pulse, item)
        else:
            row.state_stack.set_visible_child_name(state if state in ('done', 'failed', 'cancelled') else 'waiting')
            if state == 'failed' and j:
                row.err.set_tooltip_text(j.error)
        self._subtitle(item)

    def _pulse(self, item):
        row = item.row
        j = item.job
        if row is None or item.state != 'running' or j is None or j.progress is not None:
            if row is not None:
                row.pulsing = 0
            return False
        row.bar.pulse()
        return True

    def _on_finished(self, jobs, combines):
        self.running = False
        for item in self.items.values():
            if item.job in jobs:
                item.state = item.job.state
                self._show_state(item)
        done = [j for j in jobs if j.state == 'done']
        failed = [j for j in jobs if j.state == 'failed']
        stopped = [j for j in jobs if j.state == 'cancelled']
        bits = []
        if done:
            bits.append(f'Converted {len(done)} file{"s" if len(done) != 1 else ""}')
        if failed:
            bits.append(f'{len(failed)} failed')
        if stopped:
            bits.append(f'{len(stopped)} stopped')
        for c in combines:
            if c.output:
                bits.append(f'joined into {os.path.basename(c.output)}')
            elif c.error:
                bits.append(f'couldn’t join: {c.error}')
        msg = ', '.join(bits) or 'Nothing converted'
        msg = msg[0].upper() + msg[1:]
        folder = None
        if done and done[0].outputs:
            first = done[0].outputs[0]
            folder = first if os.path.isdir(first) else os.path.dirname(first)
        toast = Adw.Toast(title=msg, timeout=6)
        if folder:
            toast.set_button_label('Open Folder')
            toast.connect('button-clicked', lambda *_: self._launch(Gio.File.new_for_path(folder)))
        self.toasts.add_toast(toast)
        self.last_result = (done, failed, stopped, combines)
        self._refresh()

    # ---- results -------------------------------------------------------------------------

    def _launch(self, gfile, containing=False):
        launcher = Gtk.FileLauncher.new(gfile)
        if containing:
            launcher.open_containing_folder(self, None, None)
        else:
            launcher.launch(self, None, None)

    def open_result(self, item):
        if item.job and item.job.outputs:
            self._launch(Gio.File.new_for_path(item.job.outputs[0]))

    def show_result(self, item):
        if item.job and item.job.outputs:
            self._launch(Gio.File.new_for_path(item.job.outputs[0]), containing=True)

    # ---- state of the buttons ------------------------------------------------------------

    def _ordered_groups(self):
        return sorted(self.groups.values(), key=lambda g: formats.ORDER.index(g.kind))

    def _refresh(self):
        has = bool(self.items)
        self.stack.set_visible_child_name('list' if has else 'empty')
        todo = [i for i in self.items.values() if i.state in ('waiting', 'failed', 'cancelled')]
        run = self.running
        self._action('convert').set_enabled(bool(todo) and not run)
        self._action('stop').set_enabled(run)
        self._action('clear').set_enabled(has and not run)
        self._action('add-files').set_enabled(not run)
        self._action('choose-folder').set_enabled(not run)
        self._action('save-beside').set_enabled(not run and bool(self.settings['outdir']))
        self.convert_btn.set_visible(not run)
        self.stop_btn.set_visible(run)
        self.bottom.set_visible(has)
        for g in self.groups.values():
            g.dropdown.set_sensitive(not run)
            g._update_option_button()
            if run:
                g.opt_button.set_sensitive(False)
        if run:
            self.add_btn.set_tooltip_text('Add files: wait for this round to finish first')
            self.clear_btn.set_tooltip_text('Clear the list: wait for this round to finish first')
            self.folder_btn.set_tooltip_text('Results folder: wait for this round to finish first')
            self.stop_btn.set_tooltip_text('Stop converting (Esc)')
        else:
            self.add_btn.set_tooltip_text('Add files (Ctrl+O)')
            self.clear_btn.set_tooltip_text('Clear the list (Ctrl+L)' if has else 'Clear the list: add files first')
            self.folder_btn.set_tooltip_text(f'Results go to {self._outdir_name()}. Click to change')
            if todo:
                self.convert_btn.set_tooltip_text('Convert (Ctrl+Enter)')
            else:
                self.convert_btn.set_tooltip_text('Convert: change a format, or add files, first')
        n = len(self.items)
        kinds = len(self.groups)
        if n:
            text = f'{n} file{"s" if n != 1 else ""}'
            if kinds > 1:
                text += f' of {kinds} kinds'
            d = self.settings['outdir']
            where = 'Saved next to the originals' if not d else f'Saved in {self._outdir_name()}'
            self.summary.set_text(f'{text}\n{where}')
            self.summary.set_tooltip_text(f'{text}. {where}')

    def toast(self, text):
        self.toasts.add_toast(Adw.Toast(title=text, timeout=4))

    def _on_close(self, *_):
        if self.running:
            self.runner.cancel()
        w, h = self.get_default_size()
        if w > 0 and h > 0 and not self.is_maximized():
            self.settings.data['width'], self.settings.data['height'] = w, h
            self.settings.save()
        return False


GObject.type_ensure(Adw.ActionRow)
