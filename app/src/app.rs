//! The window: a drop zone, then the files grouped by kind, each group with its own output
//! format and options, and a Convert button.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use cocoon_core::engines;
use cocoon_core::formats::{self, Choices, Kind, ORDER, Opt, Target};
use cocoon_core::instance::Listener;
use cocoon_core::jobs::{Batch, Combine, Job, State, Status};
use cocoon_core::settings::{Options, Paths, Settings};
use cocoon_core::tools;
use egui::{Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};
use sedge_kit::{self as kit, icons};
use serde_json::Value;

use crate::legal;

pub const APP_ID: &str = "io.github.webhookstudios.Cocoon";
const WEBSITE: &str = "https://webhookstudioapps.netlify.app/apps/cocoon";
const ISSUES: &str = "https://github.com/webhookstudios/cocoon/issues";
const COLUMN: f32 = 760.0;

/// What a later start (or the command line) asked for.
#[derive(Default, Debug)]
pub struct Request {
    pub to: Option<String>,
    pub now: bool,
    pub files: Vec<PathBuf>,
}

impl Request {
    /// Reads `--to FORMAT`, `--now`, `--` and file names.
    pub fn parse(args: &[String]) -> Request {
        let mut r = Request::default();
        let mut options = true;
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--to" if options => r.to = it.next().map(|s| s.to_lowercase()),
                s if options && s.starts_with("--to=") => r.to = Some(s[5..].to_lowercase()),
                "--now" if options => r.now = true,
                "--" if options => options = false,
                s if options && s.starts_with("-psn_") => {}
                s if options && s.starts_with("--") => {}
                s => r.files.push(PathBuf::from(s.strip_prefix("file://").map(percent_decode).unwrap_or_else(|| s.to_string()))),
            }
        }
        r
    }

    /// The same request as arguments, to hand to a window that is already open.
    pub fn to_args(&self) -> Vec<String> {
        let mut a = Vec::new();
        if let Some(t) = &self.to {
            a.extend(["--to".to_string(), t.clone()]);
        }
        if self.now {
            a.push("--now".into());
        }
        a.push("--".into());
        a.extend(self.files.iter().map(|p| p.to_string_lossy().into_owned()));
        a
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

struct Item {
    path: PathBuf,
    name: String,
    size: u64,
    info: String,
    job: Option<Arc<Job>>,
}

impl Item {
    /// None: not converted yet (or reset).
    fn status(&self) -> Option<Status> {
        self.job.as_ref().map(|j| j.status())
    }

    fn todo(&self) -> bool {
        self.job.as_ref().is_none_or(|j| matches!(j.status().state, State::Failed | State::Cancelled))
    }
}

struct Group {
    kind: Kind,
    items: Vec<Item>,
    target: &'static Target,
    opts: Options,
}

impl Group {
    fn visible_options(&self) -> Vec<Opt> {
        self.target.options.iter().copied().filter(|o| *o != Opt::Combine || self.items.len() > 1).collect()
    }

    fn combines(&self) -> bool {
        self.target.key == "merge" || (self.target.ext == "pdf" && self.target.options.contains(&Opt::Combine) && self.opts.on(Opt::Combine) && self.items.len() > 1)
    }
}

enum Msg {
    Files(Vec<PathBuf>),
    Folder(PathBuf),
    Info(PathBuf, String),
}

#[derive(Clone)]
enum Action {
    AddFiles,
    ChooseFolder,
    SaveBeside,
    Clear,
    Convert,
    Stop,
    Remove(Kind, usize),
    SetTarget(Kind, &'static str),
    SetOpt(Kind, Opt, Value),
    Open(PathBuf),
    Show(PathBuf),
    Url(String),
    Dialog(Dialog),
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dialog {
    About,
    Shortcuts,
    Legal,
}

struct Toast {
    text: String,
    folder: Option<PathBuf>,
    until: Instant,
}

pub struct App {
    paths: Paths,
    settings: Settings,
    /// Keeps Cocoon in the shared Sedge look (webhookstudios/theme.json).
    follower: kit::shared::Follower,
    groups: Vec<Group>,
    batch: Option<Batch>,
    toast: Option<Toast>,
    dialog: Option<Dialog>,
    legal_tab: legal::Tab,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    actions: Vec<Action>,
    look: (String, String, String, bool),
    icon: Option<egui::TextureHandle>,
    instance: Option<Listener>,
    /// Waiting for the description thread to finish before starting (`--now`).
    pending: Vec<Request>,
    ctx: egui::Context,
    /// For tests: COCOON_SHOT=<file> saves a picture of the window and quits.
    shot: Option<(PathBuf, Instant, bool)>,
}

fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Video => icons::FILM_STRIP,
        Kind::Audio => icons::MUSIC_NOTES,
        Kind::Image => icons::IMAGE,
        Kind::Document => icons::FILE_TEXT,
        Kind::Presentation => icons::PRESENTATION_CHART,
        Kind::Spreadsheet => icons::TABLE,
        Kind::Pdf => icons::FILE_PDF,
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, first: Request, instance: Option<Listener>) -> App {
        kit::install_fonts(&cc.egui_ctx);
        let paths = Paths::get();
        let existed = paths.config.join("settings.json").exists();
        let mut settings = Settings::load(&paths.config);
        let follower = kit::shared::Follower::new("io.github.webhookstudios.Cocoon", "Cocoon", &mut settings.theme, &mut settings.scheme, &mut settings.accent, existed);
        let (tx, rx) = channel();
        let ctx = cc.egui_ctx.clone();
        if let Some(l) = &instance {
            let c = ctx.clone();
            l.on_request(move || c.request_repaint());
        }
        #[cfg(target_os = "macos")]
        {
            let c = ctx.clone();
            crate::mac_open::on_open(move || c.request_repaint());
        }
        let icon = image::load_from_memory(include_bytes!("../assets/cocoon-256.png")).ok().map(|i| {
            let i = i.to_rgba8();
            let img = egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw());
            cc.egui_ctx.load_texture("cocoon-icon", img, egui::TextureOptions::LINEAR)
        });
        let shot = std::env::var_os("COCOON_SHOT").map(|p| (PathBuf::from(p), Instant::now(), false));
        let mut app = App {
            paths,
            settings,
            follower,
            groups: Vec::new(),
            batch: None,
            toast: None,
            dialog: None,
            legal_tab: legal::Tab::default(),
            tx,
            rx,
            actions: Vec::new(),
            look: Default::default(),
            icon,
            instance,
            pending: Vec::new(),
            ctx,
            shot,
        };
        if let Ok(d) = std::env::var("COCOON_SHOT_DIALOG") {
            app.dialog = match d.as_str() {
                "about" => Some(Dialog::About),
                "legal" => Some(Dialog::Legal),
                "shortcuts" => Some(Dialog::Shortcuts),
                _ => None,
            };
        }
        if !first.files.is_empty() {
            app.request(first);
        }
        app
    }

    fn running(&self) -> bool {
        self.batch.is_some()
    }

    fn toast(&mut self, text: impl Into<String>, folder: Option<PathBuf>) {
        let secs = if folder.is_some() { 7 } else { 4 };
        self.toast = Some(Toast { text: text.into(), folder, until: Instant::now() + Duration::from_secs(secs) });
    }

    // ---- adding files ----------------------------------------------------------------------

    fn request(&mut self, r: Request) {
        if self.running() {
            self.toast("Wait for this round to finish, then add more", None);
            return;
        }
        let added = self.add_paths(&r.files);
        if let Some(to) = &r.to {
            let mut used = false;
            for g in &mut self.groups {
                if let Some(t) = formats::target(g.kind, to) {
                    g.target = t;
                    used = true;
                }
            }
            if !used && !r.files.is_empty() {
                self.toast(format!("These files can’t become {}", to.to_uppercase()), None);
                return;
            }
        }
        if r.now && added > 0 {
            self.actions.push(Action::Convert);
        }
    }

    /// Adds files (and the files directly inside folders); returns how many were new.
    fn add_paths(&mut self, paths: &[PathBuf]) -> usize {
        let mut expanded = Vec::new();
        for p in paths {
            if p.is_dir() {
                let mut inside: Vec<PathBuf> = std::fs::read_dir(p)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|f| f.is_file() && !f.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
                    .collect();
                inside.sort();
                expanded.extend(inside);
            } else if p.is_file() {
                expanded.push(p.clone());
            }
        }
        let mut skipped = Vec::new();
        let mut added = Vec::new();
        for p in expanded {
            let p = std::fs::canonicalize(&p).map(|c| simplify(&c)).unwrap_or(p);
            if self.groups.iter().any(|g| g.items.iter().any(|i| i.path == p)) {
                continue;
            }
            let Some(kind) = formats::kind_of(&p) else {
                skipped.push(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                continue;
            };
            let gi = match self.groups.iter().position(|g| g.kind == kind) {
                Some(i) => i,
                None => {
                    let target = self.settings.target_key(kind).and_then(|k| formats::target(kind, k)).unwrap_or_else(|| formats::default_target(kind, Some(&p)));
                    self.groups.push(Group { kind, items: vec![], target, opts: Options::from_settings(&self.settings) });
                    self.groups.sort_by_key(|g| ORDER.iter().position(|k| *k == g.kind));
                    self.groups.iter().position(|g| g.kind == kind).unwrap()
                }
            };
            let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            self.groups[gi].items.push(Item { path: p.clone(), name, size, info: String::new(), job: None });
            added.push((p, kind));
        }
        if !skipped.is_empty() {
            let more = if skipped.len() > 3 { format!(" and {} more", skipped.len() - 3) } else { String::new() };
            self.toast(format!("Can’t convert {}{more}", skipped[..skipped.len().min(3)].join(", ")), None);
        }
        let n = added.len();
        if n > 0 {
            let tx = self.tx.clone();
            let ctx = self.ctx.clone();
            // Pictures are quick; videos and songs take a moment each, so they go last.
            added.sort_by_key(|(_, k)| *k != Kind::Image);
            std::thread::spawn(move || {
                for (p, k) in added {
                    let info = engines::describe(k, &p);
                    if !info.is_empty() {
                        let _ = tx.send(Msg::Info(p, info));
                        ctx.request_repaint();
                    }
                }
            });
        }
        n
    }

    fn pick_files(&mut self) {
        if self.running() {
            return;
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let mut all: Vec<&str> = Vec::new();
            for k in ORDER {
                all.extend(k.all_extensions());
            }
            let mut d = rfd::AsyncFileDialog::new().set_title("Add Files to Convert").add_filter("Files Cocoon can convert", &all);
            for k in ORDER {
                d = d.add_filter(k.title(), &k.all_extensions());
            }
            if let Some(files) = pollster::block_on(d.pick_files()) {
                let _ = tx.send(Msg::Files(files.iter().map(|f| f.path().to_path_buf()).collect()));
                ctx.request_repaint();
            }
        });
    }

    fn pick_folder(&mut self) {
        if self.running() {
            return;
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        let start = self.settings.outdir().filter(|d| d.is_dir());
        std::thread::spawn(move || {
            let mut d = rfd::AsyncFileDialog::new().set_title("Save Results In");
            if let Some(s) = start {
                d = d.set_directory(s);
            }
            if let Some(f) = pollster::block_on(d.pick_folder()) {
                let _ = tx.send(Msg::Folder(f.path().to_path_buf()));
                ctx.request_repaint();
            }
        });
    }

    fn outdir_name(&self) -> String {
        match self.settings.outdir() {
            None => "the same folder as each original".into(),
            Some(d) => home_short(&d),
        }
    }

    fn set_outdir(&mut self, d: Option<PathBuf>) {
        self.settings.outdir = d.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        self.settings.save();
        let msg = format!("Results go to {}", self.outdir_name());
        self.toast(msg, None);
    }

    // ---- converting ------------------------------------------------------------------------

    fn reset_group(&mut self, kind: Kind) {
        if let Some(g) = self.groups.iter_mut().find(|g| g.kind == kind) {
            for i in &mut g.items {
                if i.job.as_ref().is_some_and(|j| matches!(j.status().state, State::Done | State::Failed | State::Cancelled)) {
                    i.job = None;
                }
            }
        }
    }

    fn convert(&mut self) {
        if self.running() {
            return;
        }
        let outdir = self.settings.outdir();
        if let Some(d) = &outdir
            && !d.is_dir() {
                self.toast("The results folder is gone. Pick another one, or save next to the originals", None);
                return;
            }
        let cache = self.paths.cache.clone();
        let mut jobs = Vec::new();
        let mut combines = Vec::new();
        for g in &mut self.groups {
            let combine = g.combines();
            let stage = if combine && g.items.iter().any(Item::todo) { Combine::make_stage(&cache).ok() } else { None };
            let mut group_jobs = Vec::new();
            for item in g.items.iter_mut().filter(|i| i.todo()) {
                let mut job = Job::new(item.path.clone(), g.kind, g.target, g.opts.clone(), outdir.clone(), cache.clone());
                job.stage_dir = stage.clone();
                let job = Arc::new(job);
                item.job = Some(job.clone());
                group_jobs.push(job);
            }
            if let Some(stage) = stage {
                let folder = outdir.clone().or_else(|| g.items[0].path.parent().map(Path::to_path_buf)).unwrap_or_default();
                combines.push(Arc::new(Combine::new(group_jobs.clone(), folder, g.kind.combined_stem().to_string(), stage)));
            }
            jobs.extend(group_jobs);
        }
        if jobs.is_empty() {
            self.toast("Everything here is already converted", None);
            return;
        }
        let ctx = self.ctx.clone();
        let workers = std::env::var("COCOON_WORKERS").ok().and_then(|w| w.parse().ok()).unwrap_or(2);
        self.batch = Some(Batch::start(jobs, combines, workers, Arc::new(move || ctx.request_repaint())));
    }

    fn finish_batch(&mut self) {
        let Some(batch) = self.batch.take() else { return };
        let st: Vec<Status> = batch.jobs.iter().map(|j| j.status()).collect();
        let count = |s: State| st.iter().filter(|x| x.state == s).count();
        let (done, failed, stopped) = (count(State::Done), count(State::Failed), count(State::Cancelled));
        let mut bits = Vec::new();
        if done > 0 {
            bits.push(format!("Converted {done} file{}", if done == 1 { "" } else { "s" }));
        }
        if failed > 0 {
            bits.push(format!("{failed} failed"));
        }
        if stopped > 0 {
            bits.push(format!("{stopped} stopped"));
        }
        for c in &batch.combines {
            match c.result() {
                Some(Ok(p)) => bits.push(format!("joined into {}", file_name(&p))),
                Some(Err(e)) => bits.push(format!("couldn’t join: {e}")),
                None => {}
            }
        }
        let mut msg = if bits.is_empty() { "Nothing converted".to_string() } else { bits.join(", ") };
        if let Some(f) = msg.get(..1) {
            msg = f.to_uppercase() + &msg[1..];
        }
        let folder = st.iter().find(|s| s.state == State::Done).and_then(|s| s.outputs.first()).map(|o| if o.is_dir() { o.clone() } else { o.parent().map(Path::to_path_buf).unwrap_or_default() });
        self.toast(msg, folder);
    }

    // ---- results ---------------------------------------------------------------------------

    fn open_path(&mut self, p: &Path) {
        if let Err(e) = open::that_detached(p) {
            self.toast(format!("Couldn’t open it: {e}"), None);
        }
    }

    fn show_in_folder(&mut self, p: &Path) {
        let shown = if cfg!(target_os = "macos") {
            std::process::Command::new("open").arg("-R").arg(p).spawn().is_ok()
        } else if cfg!(windows) {
            let mut arg = std::ffi::OsString::from("/select,");
            arg.push(p);
            std::process::Command::new("explorer").arg(arg).spawn().is_ok()
        } else {
            // The file manager's own "show this item", when it offers one.
            std::process::Command::new("dbus-send")
                .args(["--session", "--dest=org.freedesktop.FileManager1", "--type=method_call", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
                .arg(format!("array:string:{}", tools::file_url(p)))
                .arg("string:")
                .status()
                .is_ok_and(|s| s.success())
        };
        if !shown
            && let Some(dir) = p.parent() {
                let dir = dir.to_path_buf();
                self.open_path(&dir);
            }
    }

    // ---- per frame -------------------------------------------------------------------------

    fn frame_start(&mut self, ctx: &egui::Context) {
        let s = &mut self.settings;
        if self.follower.poll(ctx, &mut s.theme, &mut s.scheme, &mut s.accent) {
            s.save();
        }
        let system_dark = ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true);
        let look = (self.settings.theme.clone(), self.settings.scheme.clone(), self.settings.accent.clone(), system_dark);
        if look != self.look {
            let p = kit::Palette::resolve(&look.0, &look.1, &look.2, look.3);
            kit::apply(ctx, &p);
            self.look = look;
        }
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Files(f) => self.request(Request { files: f, ..Default::default() }),
                Msg::Folder(d) => self.set_outdir(Some(d)),
                Msg::Info(p, info) => {
                    for g in &mut self.groups {
                        for i in &mut g.items {
                            if i.path == p {
                                i.info = info.clone();
                            }
                        }
                    }
                }
            }
        }
        let mut later = Vec::new();
        if let Some(l) = &self.instance {
            while let Some(args) = l.request() {
                later.push(Request::parse(&args));
            }
        }
        #[cfg(target_os = "macos")]
        {
            let opened = crate::mac_open::take();
            if !opened.is_empty() {
                later.push(Request { files: opened.into_iter().map(PathBuf::from).collect(), ..Default::default() });
            }
        }
        if !later.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        for r in later {
            if self.running() {
                self.pending.push(r);
            } else {
                self.request(r);
            }
        }
        if self.batch.as_ref().is_some_and(Batch::finished) {
            self.finish_batch();
            for r in std::mem::take(&mut self.pending) {
                self.request(r);
            }
        }
        if self.toast.as_ref().is_some_and(|t| Instant::now() > t.until) {
            self.toast = None;
        }
        if let Some(t) = &self.toast {
            ctx.request_repaint_after(t.until.saturating_duration_since(Instant::now()));
        }
        if self.running() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        // Files dropped on the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() {
            self.request(Request { files: dropped, ..Default::default() });
        }
        self.keys(ctx);
    }

    fn keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut, Modifiers};
        let sc = |m, k| KeyboardShortcut::new(m, k);
        let cmd = Modifiers::COMMAND;
        let mut acts = Vec::new();
        ctx.input_mut(|i| {
            if i.consume_shortcut(&sc(cmd, Key::O)) {
                acts.push(Action::AddFiles);
            }
            if i.consume_shortcut(&sc(cmd, Key::Enter)) {
                acts.push(Action::Convert);
            }
            if i.consume_shortcut(&sc(cmd, Key::L)) {
                acts.push(Action::Clear);
            }
            if i.consume_shortcut(&sc(cmd, Key::Q)) {
                acts.push(Action::Quit);
            }
            if i.consume_shortcut(&sc(cmd | Modifiers::SHIFT, Key::Slash)) || i.consume_shortcut(&sc(cmd, Key::Questionmark)) || i.consume_shortcut(&sc(Modifiers::NONE, Key::F1)) {
                acts.push(Action::Dialog(Dialog::Shortcuts));
            }
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.dialog.is_some() {
                self.dialog = None;
            } else if self.running() {
                acts.push(Action::Stop);
            }
        }
        self.actions.extend(acts);
    }

    fn apply_actions(&mut self, ctx: &egui::Context) {
        for a in std::mem::take(&mut self.actions) {
            match a {
                Action::AddFiles => self.pick_files(),
                Action::ChooseFolder => self.pick_folder(),
                Action::SaveBeside => self.set_outdir(None),
                Action::Clear => {
                    if !self.running() {
                        self.groups.clear();
                    }
                }
                Action::Convert => self.convert(),
                Action::Stop => {
                    if let Some(b) = &self.batch {
                        b.cancel();
                    }
                }
                Action::Remove(kind, i) => {
                    if !self.running()
                        && let Some(gi) = self.groups.iter().position(|g| g.kind == kind) {
                            if i < self.groups[gi].items.len() {
                                self.groups[gi].items.remove(i);
                            }
                            if self.groups[gi].items.is_empty() {
                                self.groups.remove(gi);
                            }
                        }
                }
                Action::SetTarget(kind, key) => {
                    if let Some(g) = self.groups.iter_mut().find(|g| g.kind == kind)
                        && let Some(t) = formats::target(kind, key)
                            && g.target != t {
                                g.target = t;
                                self.settings.targets.insert(kind.key().into(), key.into());
                                self.settings.save();
                                self.reset_group(kind);
                            }
                }
                Action::SetOpt(kind, o, v) => {
                    if let Some(g) = self.groups.iter_mut().find(|g| g.kind == kind)
                        && g.opts.0.get(o.key()) != Some(&v) {
                            g.opts.set(o, v.clone());
                            self.settings.options.insert(o.key().into(), v);
                            self.settings.save();
                            self.reset_group(kind);
                        }
                }
                Action::Open(p) => self.open_path(&p),
                Action::Show(p) => self.show_in_folder(&p),
                Action::Url(u) => {
                    let _ = open::that_detached(u);
                }
                Action::Dialog(d) => self.dialog = Some(d),
                Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    pub fn on_exit(&mut self, ctx: &egui::Context) {
        if let Some(b) = &self.batch {
            b.cancel();
        }
        if let Some(r) = ctx.input(|i| i.viewport().inner_rect) {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            if !maximized && r.width() > 100.0 {
                self.settings.width = r.width();
                self.settings.height = r.height();
            }
        }
        self.settings.save();
    }

    // ---- drawing ---------------------------------------------------------------------------

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.frame_start(&ctx);
        let p = kit::palette(&ctx);
        let has = !self.groups.is_empty();

        egui::Panel::top("header")
            .exact_size(48.0)
            .frame(egui::Frame::new().fill(p.header_bg).inner_margin(Margin::symmetric(10, 6)).stroke(Stroke::new(1.0, p.line)))
            .show(ui, |ui| self.header(ui));

        if has {
            egui::Panel::bottom("bottom")
                .exact_size(64.0)
                .frame(egui::Frame::new().fill(p.header_bg).inner_margin(Margin::symmetric(16, 10)).stroke(Stroke::new(1.0, p.line)))
                .show(ui, |ui| self.bottom_bar(ui));
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.view_bg)).show(ui, |ui| {
            if has { self.list(ui) } else { self.empty(ui) }
            let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
            if hovering {
                let r = ui.max_rect().shrink(6.0);
                ui.painter().rect_stroke(r, CornerRadius::same(14), Stroke::new(3.0, p.accent), egui::StrokeKind::Inside);
            }
        });

        self.toast_ui(&ctx);
        let s = &mut self.settings;
        if kit::shared::overlays(&ctx, &mut self.follower, &mut s.theme, &mut s.scheme, &mut s.accent).changed {
            s.save();
        }
        self.dialogs(&ctx);
        self.apply_actions(&ctx);
        self.take_shot(&ctx);
    }

    fn header(&mut self, ui: &mut Ui) {
        let run = self.running();
        let has = !self.groups.is_empty();
        ui.horizontal_centered(|ui| {
            if kit::icon_button_sized(ui, icons::PLUS, "Add files (Ctrl+O)", 18.0, !run, Some("wait for this round to finish first")).clicked() {
                self.actions.push(Action::AddFiles);
            }
            let tip = format!("Results go to {}. Click to change", self.outdir_name());
            if kit::icon_button_sized(ui, icons::FOLDER_SIMPLE, &tip, 18.0, !run, Some("wait for this round to finish first")).clicked() {
                self.actions.push(Action::ChooseFolder);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let menu = kit::icon_button(ui, icons::LIST, "Main menu");
                self.main_menu(&menu);
                let (enabled, why) = if run { (false, "wait for this round to finish first") } else { (has, "add files first") };
                if kit::icon_button_sized(ui, icons::BROOM, "Clear the list (Ctrl+L)", 18.0, enabled, Some(why)).clicked() {
                    self.actions.push(Action::Clear);
                }
            });
        });
    }

    fn main_menu(&mut self, button: &egui::Response) {
        let run = self.running();
        let beside = self.settings.outdir.is_empty();
        // A click on the themes header or switch keeps the menu open; the items close it themselves.
        egui::Popup::menu(button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            let s = &mut self.settings;
            if kit::shared::theme_section(ui, &mut self.follower, &mut s.theme, &mut s.scheme, &mut s.accent).changed {
                s.save();
            }
            ui.separator();
            if ui.add_enabled(!run && !beside, egui::Button::new(format!("{}  Save Next to the Originals", icons::ARROW_BEND_UP_LEFT))).on_disabled_hover_text(if beside { "Already saving next to the originals" } else { "Wait for this round to finish first" }).clicked() {
                self.actions.push(Action::SaveBeside);
                ui.close();
            }
            if ui.add_enabled(!run, egui::Button::new(format!("{}  Choose a Folder for Results…", icons::FOLDER_SIMPLE))).clicked() {
                self.actions.push(Action::ChooseFolder);
                ui.close();
            }
            ui.separator();
            if ui.add_enabled(!run && !self.groups.is_empty(), egui::Button::new(format!("{}  Clear the List", icons::BROOM))).clicked() {
                self.actions.push(Action::Clear);
                ui.close();
            }
            ui.separator();
            for (icon, label, d) in [(icons::KEYBOARD, "Keyboard Shortcuts", Dialog::Shortcuts), (icons::SCALES, "Legal & Privacy", Dialog::Legal), (icons::INFO, "About Cocoon", Dialog::About)] {
                if ui.button(format!("{icon}  {label}")).clicked() {
                    self.actions.push(Action::Dialog(d));
                    ui.close();
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                ui.separator();
                if ui.button(format!("{}  Quit", icons::SIGN_OUT)).clicked() {
                    self.actions.push(Action::Quit);
                }
            }
        });
    }

    fn empty(&mut self, ui: &mut Ui) {
        let p = kit::palette(ui.ctx());
        let zone = ui.max_rect().shrink(18.0);
        // A dashed outline: drop files anywhere in here.
        let painter = ui.painter();
        let stroke = Stroke::new(2.0, kit::mix(p.view_bg, p.fg, 0.18));
        let r = 16.0;
        let pts = rounded_outline(zone, r);
        painter.extend(egui::Shape::dashed_line(&pts, stroke, 9.0, 7.0));

        let mut content = egui::Ui::new(ui.ctx().clone(), ui.scope_id().with("empty"), egui::UiBuilder::new().max_rect(zone.shrink(24.0)).layout(Layout::top_down(Align::Center)));
        let h = 128.0 + 14.0 + 34.0 + 50.0 + 54.0;
        content.add_space(((zone.height() - 48.0 - h) / 2.0).max(0.0));
        if let Some(icon) = &self.icon {
            content.add(egui::Image::new(icon).fit_to_exact_size(Vec2::splat(128.0)));
        }
        content.add_space(14.0);
        content.label(kit::display("Drop files to convert", 26.0));
        content.add_space(4.0);
        content.add(egui::Label::new(RichText::new("Videos, music, pictures, documents, slides, spreadsheets and PDFs. Mix them as you like.").color(p.muted)).wrap());
        content.add_space(18.0);
        let b = egui::Button::new(RichText::new("Choose Files…").size(15.0).strong().color(p.accent_fg)).fill(p.accent_bg).corner_radius(CornerRadius::same(20)).min_size(Vec2::new(170.0, 40.0));
        if content.add(b).on_hover_text("Add files (Ctrl+O)").clicked() {
            self.actions.push(Action::AddFiles);
        }

        // Legal & privacy, small, bottom left.
        let at = egui::pos2(zone.left() + 14.0, zone.bottom() - 26.0);
        let mut corner = egui::Ui::new(ui.ctx().clone(), ui.scope_id().with("legal-link"), egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(at, Vec2::new(200.0, 22.0))));
        if subtle_link(&mut corner, "Legal & privacy", "Privacy, terms and credits") {
            self.actions.push(Action::Dialog(Dialog::Legal));
        }
    }

    fn list(&mut self, ui: &mut Ui) {
        let run = self.running();
        let mut acts = Vec::new();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let full = ui.available_width();
            let width = (full - 32.0).min(COLUMN);
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(((full - width) / 2.0).max(0.0));
                ui.vertical(|ui| {
                    ui.set_width(width);
                    for g in &self.groups {
                        group_ui(ui, g, run, &mut acts);
                        ui.add_space(22.0);
                    }
                });
            });
            ui.add_space(10.0);
        });
        self.actions.extend(acts);
    }

    fn bottom_bar(&mut self, ui: &mut Ui) {
        let p = kit::palette(ui.ctx());
        let run = self.running();
        let n: usize = self.groups.iter().map(|g| g.items.len()).sum();
        let todo = self.groups.iter().any(|g| g.items.iter().any(Item::todo));
        let mut text = format!("{n} file{}", if n == 1 { "" } else { "s" });
        if self.groups.len() > 1 {
            text += &format!(" of {} kinds", self.groups.len());
        }
        let where_ = match self.settings.outdir() {
            None => "Saved next to the originals".to_string(),
            Some(d) => format!("Saved in {}", home_short(&d)),
        };
        ui.horizontal_centered(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let size = Vec2::new(150.0, 40.0);
                if run {
                    let b = egui::Button::new(RichText::new("Stop").size(15.0).strong().color(Color32::WHITE)).fill(Color32::from_rgb(0xc0, 0x39, 0x2b)).corner_radius(CornerRadius::same(20)).min_size(size);
                    if ui.add(b).on_hover_text("Stop converting (Esc)").clicked() {
                        self.actions.push(Action::Stop);
                    }
                } else {
                    let b = egui::Button::new(RichText::new("Convert").size(15.0).strong().color(p.accent_fg)).fill(p.accent_bg).corner_radius(CornerRadius::same(20)).min_size(size);
                    let r = ui.add_enabled(todo, b);
                    let r = if todo { r.on_hover_text("Convert (Ctrl+Enter)") } else { r.on_disabled_hover_text("Convert: change a format, or add files, first") };
                    if r.clicked() {
                        self.actions.push(Action::Convert);
                    }
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(&text).strong()).truncate());
                        ui.add(egui::Label::new(RichText::new(&where_).color(p.muted).size(13.0)).truncate());
                    });
                });
            });
        });
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.toast else { return };
        let p = kit::palette(ctx);
        let bottom = if self.groups.is_empty() { 24.0 } else { 80.0 };
        let mut act = None;
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -bottom))
            .constrain_to(ctx.content_rect())
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(kit::mix(p.fg, p.window_bg, 0.06))
                    .corner_radius(CornerRadius::same(20))
                    .inner_margin(Margin::symmetric(18, 10))
                    .shadow(egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(60) })
                    .show(ui, |ui| {
                        ui.set_max_width((ctx.content_rect().width() - 80.0).min(560.0));
                        ui.horizontal(|ui| {
                            let fg = p.window_bg;
                            ui.add(egui::Label::new(RichText::new(&t.text).strong().color(fg)).wrap());
                            if let Some(f) = &t.folder
                                && ui.add(egui::Button::new(RichText::new("Open Folder").strong().color(fg)).frame(false)).clicked() {
                                    act = Some(Action::Open(f.clone()));
                                }
                        });
                    });
            });
        if let Some(a) = act {
            self.actions.push(a);
            self.toast = None;
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(d) = self.dialog else { return };
        let p = kit::palette(ctx);
        // Dim what's behind.
        egui::Area::new(egui::Id::unique("dim")).order(egui::Order::Middle).fixed_pos(egui::Pos2::ZERO).show(ctx, |ui| {
            let r = ctx.content_rect();
            let resp = ui.allocate_rect(r, Sense::click());
            ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(if p.dark { 110 } else { 70 }));
            if resp.clicked() {
                self.dialog = None;
            }
        });
        let title = match d {
            Dialog::About => "About Cocoon",
            Dialog::Shortcuts => "Keyboard Shortcuts",
            Dialog::Legal => "Legal & Privacy",
        };
        let mut open = true;
        let mut acts = Vec::new();
        egui::Window::new(title).id(egui::Id::unique("dialog")).order(egui::Order::Foreground).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).open(&mut open).show(ctx, |ui| match d {
            Dialog::About => about(ui, self.icon.as_ref(), &mut acts),
            Dialog::Shortcuts => shortcuts(ui),
            Dialog::Legal => {
                if let Some(url) = legal::show(ui, &mut self.legal_tab) {
                    acts.push(Action::Url(url));
                }
            }
        });
        if !open {
            self.dialog = None;
        }
        self.actions.extend(acts);
    }

    fn take_shot(&mut self, ctx: &egui::Context) {
        let Some((path, since, asked)) = &mut self.shot else { return };
        ctx.request_repaint_after(Duration::from_millis(200));
        if *asked {
            return;
        }
        let wait = std::env::var("COCOON_SHOT_WAIT").ok().and_then(|w| w.parse().ok()).unwrap_or(2.0);
        let busy = self.batch.is_some() || !self.actions.is_empty();
        if since.elapsed().as_secs_f32() > wait && !busy {
            let path = path.clone();
            let c = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                let raw: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                let _ = image::save_buffer(&path, &raw, img.width() as u32, img.height() as u32, image::ColorType::Rgba8);
                c.send_viewport_cmd(egui::ViewportCommand::Close);
            })));
            *asked = true;
        }
    }
}

fn group_ui(ui: &mut Ui, g: &Group, run: bool, acts: &mut Vec<Action>) {
    let p = kit::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(kit::display(g.kind.title(), 19.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let opts = g.visible_options();
            let tip = if opts.is_empty() { format!("{} has no options", g.target.label) } else { format!("Options for {}", g.target.label) };
            let why = if run { "wait for this round to finish first" } else { "pick a format that has some" };
            let b = kit::icon_button_sized(ui, icons::SLIDERS_HORIZONTAL, &tip, 17.0, !run && !opts.is_empty(), Some(why));
            egui::Popup::menu(&b).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| options_ui(ui, g, &opts, acts));
            // Room left beside the title; the menu shrinks, and "to" goes, when it's tight.
            let room = ui.available_width();
            let show_to = room > 230.0 + 30.0;
            let width = (room - if show_to { 34.0 } else { 6.0 }).clamp(110.0, 230.0);
            ui.add_enabled_ui(!run, |ui| {
                egui::ComboBox::from_id_salt(("format", g.kind.key()))
                    .selected_text(RichText::new(g.target.label))
                    .truncate()
                    .width(width)
                    .height(420.0)
                    .show_ui(ui, |ui| {
                        for t in formats::targets_for(g.kind) {
                            if ui.selectable_label(std::ptr::eq(t, g.target), t.label).clicked() {
                                acts.push(Action::SetTarget(g.kind, t.key));
                            }
                        }
                    })
                    .response
                    .on_hover_text(format!("What to turn the {} into", g.kind.title().to_lowercase()));
            });
            if show_to {
                ui.label(RichText::new("to").color(p.muted));
            }
        });
    });
    ui.add_space(6.0);
    kit::card(ui).inner_margin(Margin::symmetric(4, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for (i, item) in g.items.iter().enumerate() {
            if i > 0 {
                let y = ui.cursor().top();
                ui.painter().hline(ui.max_rect().x_range().shrink(12.0), y, Stroke::new(1.0, kit::mix(p.line, p.card_bg, 0.4)));
            }
            row_ui(ui, g, i, item, run, acts);
        }
    });
}

fn options_ui(ui: &mut Ui, g: &Group, opts: &[Opt], acts: &mut Vec<Action>) {
    let p = kit::palette(ui.ctx());
    ui.set_width(330.0);
    ui.label(RichText::new(format!("{} options", g.target.label)).strong());
    ui.add_space(4.0);
    for o in opts {
        ui.add_space(4.0);
        match o.choices() {
            Choices::List(list) => {
                ui.horizontal(|ui| {
                    ui.label(o.label());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let cur = g.opts.text(*o);
                        let label = list.iter().find(|(v, _)| *v == cur).map(|(_, l)| *l).unwrap_or(list[0].1);
                        egui::ComboBox::from_id_salt(("opt", g.kind.key(), o.key())).selected_text(label).width(170.0).show_ui(ui, |ui| {
                            for (v, l) in list {
                                if ui.selectable_label(*v == cur, *l).clicked() {
                                    acts.push(Action::SetOpt(g.kind, *o, Value::String(v.to_string())));
                                }
                            }
                        });
                    });
                });
            }
            Choices::Text => {
                ui.label(o.label());
                let mut text = g.opts.text(*o);
                let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text("All, or like 1-3, 5").desired_width(f32::INFINITY));
                if r.changed() {
                    acts.push(Action::SetOpt(g.kind, *o, Value::String(text)));
                }
                ui.label(RichText::new("Empty means every page").size(12.5).color(p.muted));
            }
            Choices::Switch => {
                let mut on = g.opts.on(*o);
                if ui.checkbox(&mut on, o.label()).changed() {
                    acts.push(Action::SetOpt(g.kind, *o, Value::Bool(on)));
                }
                ui.label(RichText::new("One file, in the order of the list").size(12.5).color(p.muted));
            }
        }
    }
}

fn row_ui(ui: &mut Ui, g: &Group, index: usize, item: &Item, run: bool, acts: &mut Vec<Action>) {
    let p = kit::palette(ui.ctx());
    let st = item.status();
    let blocked = if st.is_none() { engines::blocked(g.kind, g.target.key, &item.path) } else { None };
    ui.horizontal(|ui| {
        ui.set_min_height(54.0);
        ui.add_space(10.0);
        ui.label(RichText::new(kind_icon(g.kind)).size(20.0).color(p.muted));
        ui.add_space(4.0);
        let right_w = 150.0;
        let text_w = (ui.available_width() - right_w).max(80.0);
        ui.allocate_ui_with_layout(Vec2::new(text_w, 50.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(text_w);
            ui.add_space(8.0);
            ui.add(egui::Label::new(RichText::new(&item.name).strong()).truncate()).on_hover_text(item.path.to_string_lossy());
            let (sub, color) = subtitle(item, &st, blocked);
            let color = match color {
                Tone::Muted => p.muted,
                Tone::Error => Color32::from_rgb(0xe0, 0x5a, 0x4a),
            };
            ui.add(egui::Label::new(RichText::new(sub).size(13.0).color(color)).wrap());
            if blocked == Some("Needs LibreOffice") && ui.link(RichText::new("Get LibreOffice").size(13.0)).clicked() {
                acts.push(Action::Url(tools::LIBREOFFICE_URL.into()));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(6.0);
            match st.as_ref().map(|s| s.state) {
                None => {
                    if kit::icon_button_sized(ui, icons::X, "Remove from the list", 16.0, !run, Some("wait for this round to finish first")).clicked() {
                        acts.push(Action::Remove(g.kind, index));
                    }
                }
                Some(State::Waiting) | Some(State::Running) => {
                    let s = st.as_ref().unwrap();
                    let running = s.state == State::Running;
                    let (frac, text, tip) = match (running, s.progress) {
                        (false, _) => (0.0, String::new(), "Waiting its turn"),
                        (true, None) => (0.0, String::new(), "Converting"),
                        (true, Some(f)) => (f, format!("{}%", (f * 100.0) as u32), "Converting"),
                    };
                    ui.add_sized(Vec2::new(38.0, 20.0), egui::Label::new(RichText::new(text).size(12.5).color(p.muted)));
                    let bar = egui::ProgressBar::new(frac).desired_width(90.0).desired_height(6.0).fill(p.accent_bg).corner_radius(CornerRadius::same(3));
                    let bar = if running && s.progress.is_none() { bar.animate(true) } else { bar };
                    ui.add(bar).on_hover_text(tip);
                }
                Some(State::Done) => {
                    let out = st.as_ref().and_then(|s| s.outputs.first().cloned());
                    if let Some(out) = out {
                        if kit::icon_button_sized(ui, icons::FOLDER_OPEN, "Show in folder", 17.0, true, None).clicked() {
                            acts.push(Action::Show(out.clone()));
                        }
                        if kit::icon_button_sized(ui, icons::ARROW_SQUARE_OUT, "Open the result", 17.0, true, None).clicked() {
                            acts.push(Action::Open(out));
                        }
                    }
                    ui.label(RichText::new(icons::CHECK_CIRCLE).size(20.0).color(Color32::from_rgb(0x3f, 0xae, 0x6a))).on_hover_text("Converted");
                }
                Some(State::Failed) => {
                    if kit::icon_button_sized(ui, icons::X, "Remove from the list", 16.0, !run, Some("wait for this round to finish first")).clicked() {
                        acts.push(Action::Remove(g.kind, index));
                    }
                    let err = st.as_ref().map(|s| s.error.clone()).unwrap_or_default();
                    ui.label(RichText::new(icons::WARNING_CIRCLE).size(20.0).color(Color32::from_rgb(0xe0, 0x5a, 0x4a))).on_hover_text(err);
                }
                Some(State::Cancelled) => {
                    ui.label(RichText::new("Stopped").size(13.0).color(p.muted));
                }
            }
        });
    });
}

enum Tone {
    Muted,
    Error,
}

fn subtitle(item: &Item, st: &Option<Status>, blocked: Option<&str>) -> (String, Tone) {
    match st {
        Some(s) if s.state == State::Done && !s.outputs.is_empty() => {
            let first = &s.outputs[0];
            let mut text = if first.is_dir() {
                let n = std::fs::read_dir(first).map(|r| r.count()).unwrap_or(0);
                format!("Saved {n} pictures in “{}”", file_name(first))
            } else {
                let size = std::fs::metadata(first).map(|m| m.len()).unwrap_or(0);
                format!("Saved as {} · {}", file_name(first), formats::human_size(size))
            };
            if !s.note.is_empty() {
                text += &format!(" · {}", s.note);
            }
            (text, Tone::Muted)
        }
        Some(s) if s.state == State::Done => ("Joining failed".into(), Tone::Error),
        Some(s) if s.state == State::Failed => (s.error.clone(), Tone::Error),
        _ => {
            let ext = item.path.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_else(|| "File".into());
            let mut parts = vec![ext];
            if !item.info.is_empty() {
                parts.push(item.info.clone());
            }
            if item.size > 0 {
                parts.push(formats::human_size(item.size));
            }
            if let Some(b) = blocked {
                parts.push(b.to_string());
                return (parts.join(" · "), Tone::Error);
            }
            (parts.join(" · "), Tone::Muted)
        }
    }
}

fn about(ui: &mut Ui, icon: Option<&egui::TextureHandle>, acts: &mut Vec<Action>) {
    let p = kit::palette(ui.ctx());
    ui.set_width(380.0);
    ui.vertical_centered(|ui| {
        if let Some(i) = icon {
            ui.add(egui::Image::new(i).fit_to_exact_size(Vec2::splat(96.0)));
        }
        ui.label(kit::display("Cocoon", 26.0));
        ui.label(RichText::new(format!("Version {}", cocoon_core::VERSION)).color(p.muted));
        ui.add_space(8.0);
        ui.add(egui::Label::new("Converts videos, music, pictures, documents, slides, spreadsheets and PDFs to other formats, all on this computer.").wrap());
        let gaps = engines::missing();
        if !gaps.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("Not available here: {}", gaps.join(" "))).size(13.0).color(p.muted));
            if tools::soffice().is_none() && ui.link("Get LibreOffice").clicked() {
                acts.push(Action::Url(tools::LIBREOFFICE_URL.into()));
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let w = 3.0 * 120.0;
            ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
            if ui.add(egui::Button::new("Website").min_size(Vec2::new(110.0, 30.0))).clicked() {
                acts.push(Action::Url(WEBSITE.into()));
            }
            if ui.add(egui::Button::new("Report a Problem").min_size(Vec2::new(110.0, 30.0))).clicked() {
                acts.push(Action::Url(ISSUES.into()));
            }
            if ui.add(egui::Button::new("Legal & Privacy").min_size(Vec2::new(110.0, 30.0))).clicked() {
                acts.push(Action::Dialog(Dialog::Legal));
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("© 2026 webhookstudios · GPL-2.0-or-later").size(12.5).color(p.muted));
    });
}

fn shortcuts(ui: &mut Ui) {
    let p = kit::palette(ui.ctx());
    let cmd = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl+" };
    ui.set_width(340.0);
    let rows: Vec<(&str, Vec<(String, &str)>)> = vec![
        (
            "Converting",
            vec![(format!("{cmd}O"), "Add files"), (format!("{cmd}Enter"), "Convert"), ("Esc".into(), "Stop converting"), (format!("{cmd}L"), "Clear the list")],
        ),
        ("Window", vec![("F1".into(), "Keyboard shortcuts"), (format!("{cmd}Q"), "Quit")]),
    ];
    for (title, items) in rows {
        ui.add_space(6.0);
        ui.label(kit::display(title, 16.0));
        for (key, label) in items {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::Frame::new().fill(kit::mix(p.window_bg, p.fg, 0.08)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
                        ui.label(RichText::new(key).font(FontId::monospace(13.0)));
                    });
                });
            });
        }
    }
}

fn subtle_link(ui: &mut Ui, text: &str, tip: &str) -> bool {
    let p = kit::palette(ui.ctx());
    let r = ui.add(egui::Label::new(RichText::new(text).size(12.0).color(p.muted)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
    if r.hovered() {
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() - 1.0, Stroke::new(1.0, p.muted));
    }
    r.clicked()
}

fn rounded_outline(r: egui::Rect, rad: f32) -> Vec<egui::Pos2> {
    let mut pts = Vec::new();
    let corners = [
        (egui::pos2(r.right() - rad, r.top() + rad), -90.0_f32),
        (egui::pos2(r.right() - rad, r.bottom() - rad), 0.0),
        (egui::pos2(r.left() + rad, r.bottom() - rad), 90.0),
        (egui::pos2(r.left() + rad, r.top() + rad), 180.0),
    ];
    for (c, start) in corners {
        for i in 0..=8 {
            let a = (start + 90.0 * i as f32 / 8.0).to_radians();
            pts.push(egui::pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
        }
    }
    pts.push(pts[0]);
    pts
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Windows' canonical paths start with \\?\; people never want to see that.
fn simplify(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => p.to_path_buf(),
    }
}

fn home_short(d: &Path) -> String {
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
        && let Ok(rest) = d.strip_prefix(&home) {
            return if rest.as_os_str().is_empty() { "~".into() } else { format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()) };
        }
    d.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests() {
        let r = Request::parse(&["--to".into(), "MP3".into(), "--now".into(), "--".into(), "--odd name.wav".into(), "file:///a%20b.png".into()]);
        assert_eq!(r.to.as_deref(), Some("mp3"));
        assert!(r.now);
        assert_eq!(r.files, vec![PathBuf::from("--odd name.wav"), PathBuf::from("/a b.png")]);
        let again = Request::parse(&r.to_args());
        assert_eq!(again.files, r.files);
    }
}
