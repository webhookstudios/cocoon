//! Long jobs the app starts and then asks about: how far along, done, failed or stopped.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Default)]
pub struct Task {
    stop: AtomicBool,
    progress: Mutex<f32>,
    /// None while running; Some(Ok) when done; Some(Err(message)) when it failed or was stopped.
    end: Mutex<Option<Result<(), String>>>,
}

pub const STOPPED: &str = "Stopped";

impl Task {
    pub fn check(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Relaxed) { Err(STOPPED.into()) } else { Ok(()) }
    }
    pub fn report(&self, f: f32) {
        *self.progress.lock().unwrap_or_else(|e| e.into_inner()) = f.clamp(0.0, 1.0);
    }
    pub fn progress(&self) -> f32 {
        *self.progress.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn end(&self) -> Option<Result<(), String>> {
        self.end.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

static TASKS: LazyLock<Mutex<HashMap<String, Arc<Task>>>> = LazyLock::new(Default::default);

/// Runs `work` on its own thread under `id`.
pub fn spawn(id: &str, work: impl FnOnce(&Task) -> Result<(), String> + Send + 'static) {
    let task = Arc::new(Task::default());
    TASKS.lock().unwrap_or_else(|e| e.into_inner()).insert(id.to_string(), task.clone());
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&task)))
            .unwrap_or_else(|_| Err("Something went wrong inside Cocoon.".into()));
        *task.end.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
    });
}

pub fn get(id: &str) -> Option<Arc<Task>> {
    TASKS.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned()
}

pub fn forget(id: &str) {
    TASKS.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
}

/// The same work on this thread, for tests.
pub fn run_here(work: impl FnOnce(&Task) -> Result<(), String>) -> Result<(), String> {
    work(&Task::default())
}
