//! Cocoon's converting, with no window: what each kind of file can become, the engines that
//! do it, the job runner, settings, and keeping to one window.

pub mod engines;
pub mod formats;
pub mod instance;
pub mod jobs;
pub mod settings;
pub mod tools;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
