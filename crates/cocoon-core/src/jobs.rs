//! Conversions run on background threads, two at a time. The window reads each job's status
//! whenever it draws; `wake` tells it something changed.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::engines;
use crate::formats::{Kind, Target};
use crate::settings::Options;

/// A conversion that couldn't be done. The message is shown to the person as it is.
#[derive(Debug)]
pub struct Failed(pub String);

impl Failed {
    pub fn new(msg: impl Into<String>) -> Failed {
        Failed(msg.into())
    }
}

#[derive(Debug)]
pub struct Cancelled;

#[derive(Debug)]
pub enum Fail {
    Cancelled,
    Failed(String),
}

impl From<Failed> for Fail {
    fn from(f: Failed) -> Fail {
        Fail::Failed(f.0)
    }
}

impl From<Cancelled> for Fail {
    fn from(_: Cancelled) -> Fail {
        Fail::Cancelled
    }
}

impl From<std::io::Error> for Fail {
    fn from(e: std::io::Error) -> Fail {
        Fail::Failed(format!("Couldn't write the result: {e}"))
    }
}

pub type Res<T = ()> = Result<T, Fail>;

pub fn fail<T>(msg: impl Into<String>) -> Res<T> {
    Err(Fail::Failed(msg.into()))
}

/// The stop switch a running conversion checks.
#[derive(Clone, Default)]
pub struct Ctl(Arc<AtomicBool>);

impl Ctl {
    pub fn new() -> Ctl {
        Ctl::default()
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn check(&self) -> Res {
        if self.cancelled() { Err(Fail::Cancelled) } else { Ok(()) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Waiting,
    Running,
    Done,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct Status {
    pub state: State,
    /// None while the engine can't tell how far along it is.
    pub progress: Option<f32>,
    /// What was made: files, or one folder of pictures.
    pub outputs: Vec<PathBuf>,
    /// Files that belong with an output (pictures beside a web page).
    pub extras: Vec<PathBuf>,
    pub error: String,
    pub note: String,
}

pub type Wake = Arc<dyn Fn() + Send + Sync>;

pub struct Job {
    pub src: PathBuf,
    pub kind: Kind,
    pub target: &'static Target,
    pub opts: Options,
    /// None means next to the original.
    pub outdir: Option<PathBuf>,
    /// Set when this job's PDF is joined with others: it writes into this folder instead.
    pub stage_dir: Option<PathBuf>,
    pub cache: PathBuf,
    pub ctl: Ctl,
    status: Mutex<Status>,
    temps: Mutex<Vec<PathBuf>>,
    wake: Mutex<Option<Wake>>,
}

impl Job {
    pub fn new(src: PathBuf, kind: Kind, target: &'static Target, opts: Options, outdir: Option<PathBuf>, cache: PathBuf) -> Job {
        Job {
            src,
            kind,
            target,
            opts,
            outdir,
            stage_dir: None,
            cache,
            ctl: Ctl::new(),
            status: Mutex::new(Status { state: State::Waiting, progress: Some(0.0), outputs: vec![], extras: vec![], error: String::new(), note: String::new() }),
            temps: Mutex::new(vec![]),
            wake: Mutex::new(None),
        }
    }

    pub fn status(&self) -> Status {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Status> {
        self.status.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn changed(&self) {
        if let Some(w) = self.wake.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            w();
        }
    }

    pub fn cancel(&self) {
        self.ctl.cancel();
    }

    pub fn check(&self) -> Res {
        self.ctl.check()
    }

    /// How far along, 0..1, or None for "busy, can't tell".
    pub fn report(&self, fraction: Option<f32>) {
        self.lock().progress = fraction.map(|f| f.clamp(0.0, 1.0));
        self.changed();
    }

    pub fn note(&self, text: impl Into<String>) {
        self.lock().note = text.into();
    }

    /// A fresh folder for work in progress, removed when the job ends.
    pub fn temp_dir(&self) -> Res<PathBuf> {
        let base = self.cache.join("work");
        std::fs::create_dir_all(&base)?;
        for n in 0.. {
            let d = base.join(format!("{}-{}-{n}", std::process::id(), unique()));
            if std::fs::create_dir(&d).is_ok() {
                self.temps.lock().unwrap_or_else(|e| e.into_inner()).push(d.clone());
                return Ok(d);
            }
        }
        unreachable!()
    }

    pub fn stem(&self) -> String {
        stem_of(&self.src)
    }

    /// The folder results go into (not the staging folder of a combined PDF).
    pub fn out_folder(&self) -> PathBuf {
        self.outdir.clone().unwrap_or_else(|| self.src.parent().map(Path::to_path_buf).unwrap_or_default())
    }

    /// Where a single-file result goes.
    pub fn out_path(&self, ext: Option<&str>, stem: Option<&str>) -> PathBuf {
        let folder = self.stage_dir.clone().unwrap_or_else(|| self.out_folder());
        unique_path(&folder, stem.unwrap_or(&self.stem()), ext.unwrap_or(self.target.ext))
    }

    /// Moves a finished temp file to its final name and records it.
    pub fn place(&self, tmp: &Path, ext: Option<&str>, stem: Option<&str>) -> Res<PathBuf> {
        let dest = self.out_path(ext, stem);
        move_file(tmp, &dest)?;
        self.add_output(dest.clone());
        Ok(dest)
    }

    pub fn add_output(&self, p: PathBuf) {
        self.lock().outputs.push(p);
    }

    pub fn add_extra(&self, p: PathBuf) {
        self.lock().extras.push(p);
    }

    fn set_state(&self, s: State) {
        self.lock().state = s;
        self.changed();
    }

    fn remove_outputs(&self) {
        let mut st = self.lock();
        let mut all: Vec<PathBuf> = st.outputs.drain(..).collect();
        all.append(&mut st.extras);
        for p in all {
            if p.is_dir() {
                let _ = std::fs::remove_dir_all(&p);
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
    }

    fn clean_temps(&self) {
        for d in self.temps.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// Runs the conversion on this thread.
    pub fn run(&self) {
        self.set_state(State::Running);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engines::convert(self)));
        self.clean_temps();
        match result {
            Ok(Ok(())) => {
                self.lock().progress = Some(1.0);
                self.set_state(State::Done);
            }
            Ok(Err(Fail::Cancelled)) => {
                self.remove_outputs();
                self.set_state(State::Cancelled);
            }
            Ok(Err(Fail::Failed(msg))) => {
                self.remove_outputs();
                self.lock().error = msg;
                self.set_state(State::Failed);
            }
            Err(panic) => {
                // An engine bug must not take the window down.
                let why = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                self.remove_outputs();
                self.lock().error = format!("Something went wrong inside Cocoon{}", if why.is_empty() { String::new() } else { format!(": {why}") });
                self.set_state(State::Failed);
            }
        }
    }
}

fn unique() -> usize {
    static N: AtomicUsize = AtomicUsize::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

pub fn stem_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Converted".into())
}

/// folder/stem.ext, or "stem (2).ext" and so on if that is taken. Never overwrites.
pub fn unique_path(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    let name = |n: usize| {
        let base = if n == 1 { stem.to_string() } else { format!("{stem} ({n})") };
        if ext.is_empty() { base } else { format!("{base}.{ext}") }
    };
    let mut n = 1;
    loop {
        let p = folder.join(name(n));
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

/// A rename, or a copy when the two are on different drives.
pub fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    let _ = std::fs::remove_file(from);
    Ok(())
}

/// Jobs whose PDFs are joined into one file at the end.
pub struct Combine {
    pub jobs: Vec<Arc<Job>>,
    pub folder: PathBuf,
    pub stem: String,
    pub stage: PathBuf,
    result: Mutex<Option<Result<PathBuf, String>>>,
}

impl Combine {
    /// A fresh folder the joined jobs write their PDFs into (set it as each job's `stage_dir`).
    pub fn make_stage(cache: &Path) -> std::io::Result<PathBuf> {
        let base = cache.join("work");
        std::fs::create_dir_all(&base)?;
        let stage = base.join(format!("combine-{}-{}", std::process::id(), unique()));
        std::fs::create_dir_all(&stage)?;
        Ok(stage)
    }

    pub fn new(jobs: Vec<Arc<Job>>, folder: PathBuf, stem: String, stage: PathBuf) -> Combine {
        Combine { jobs, folder, stem, stage, result: Mutex::new(None) }
    }
    pub fn result(&self) -> Option<Result<PathBuf, String>> {
        self.result.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn finish(&self) {
        let parts: Vec<PathBuf> = self
            .jobs
            .iter()
            .map(|j| j.status())
            .filter(|s| s.state == State::Done)
            .flat_map(|s| s.outputs)
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")))
            .collect();
        let r = if parts.is_empty() {
            Err("Nothing to combine".to_string())
        } else {
            let dest = unique_path(&self.folder, &self.stem, "pdf");
            let made = if parts.len() == 1 { move_file(&parts[0], &dest).map_err(|e| e.to_string()) } else { engines::pdf::unite(&parts, &dest) };
            made.map(|_| dest)
        };
        if let Ok(dest) = &r {
            for j in &self.jobs {
                let mut st = j.lock();
                if st.state == State::Done {
                    st.outputs = vec![dest.clone()];
                }
            }
        } else {
            for j in &self.jobs {
                let mut st = j.lock();
                if st.state == State::Done {
                    st.outputs.clear();
                }
            }
        }
        *self.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        let _ = std::fs::remove_dir_all(&self.stage);
    }
}

/// One round of conversions.
pub struct Batch {
    pub jobs: Vec<Arc<Job>>,
    pub combines: Vec<Arc<Combine>>,
    finished: Arc<AtomicBool>,
}

impl Batch {
    /// Starts converting with `workers` at a time; `wake` is called on every change.
    pub fn start(jobs: Vec<Arc<Job>>, combines: Vec<Arc<Combine>>, workers: usize, wake: Wake) -> Batch {
        for j in &jobs {
            *j.wake.lock().unwrap_or_else(|e| e.into_inner()) = Some(wake.clone());
        }
        let finished = Arc::new(AtomicBool::new(false));
        let next = Arc::new(AtomicUsize::new(0));
        let (js, cs, done) = (jobs.clone(), combines.clone(), finished.clone());
        std::thread::spawn(move || {
            let threads: Vec<_> = (0..workers.max(1))
                .map(|_| {
                    let (js, next) = (js.clone(), next.clone());
                    std::thread::spawn(move || {
                        loop {
                            let i = next.fetch_add(1, Ordering::SeqCst);
                            let Some(job) = js.get(i) else { break };
                            if job.ctl.cancelled() {
                                job.set_state(State::Cancelled);
                                continue;
                            }
                            job.run();
                        }
                    })
                })
                .collect();
            for t in threads {
                let _ = t.join();
            }
            for c in &cs {
                c.finish();
            }
            done.store(true, Ordering::SeqCst);
            wake();
        });
        Batch { jobs, combines, finished }
    }

    pub fn finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    pub fn cancel(&self) {
        for j in &self.jobs {
            j.cancel();
        }
    }
}
