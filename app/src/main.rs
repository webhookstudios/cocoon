//! Cocoon: a file converter for Linux, Windows and Mac.

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app;
mod legal;
#[cfg(target_os = "macos")]
mod mac_open;

use std::path::PathBuf;

use app::{App, Request};
use cocoon_core::instance::{self, Start};
use cocoon_core::settings::{Paths, Settings};

const HELP: &str = "Cocoon — convert files to other formats

Usage: cocoon [--to FORMAT] [--now] [FILES OR FOLDERS...]

  --to FORMAT    the format to convert to, like mp4, mp3, png, pdf or docx
  --now          start converting straight away
  --new-window   open another window instead of using the one already open
  --self-check [FILE]
                 check that converting works, and write the result to FILE
  --help         show this help
  --version      show the version

Environment:
  COCOON_PROFILE_DIR   keep settings and work files in this folder
  COCOON_FFMPEG        use this FFmpeg program
  COCOON_SOFFICE       use this LibreOffice program";

fn absolute(p: PathBuf) -> PathBuf {
    if p.is_absolute() { p } else { std::env::current_dir().map(|d| d.join(&p)).unwrap_or(p) }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let mut new_window = false;
    for (i, a) in args.iter().enumerate() {
        match a.as_str() {
            "--" => break,
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("Cocoon {}", cocoon_core::VERSION);
                return Ok(());
            }
            "--self-check" => std::process::exit(check::run(args.get(i + 1).filter(|f| !f.starts_with("--")).map(PathBuf::from))),
            "--new-window" => new_window = true,
            _ => {}
        }
    }
    let mut req = Request::parse(&args);
    req.files = req.files.into_iter().map(absolute).collect();

    let paths = Paths::get();
    let mut listener = None;
    if !new_window && std::env::var_os("COCOON_SHOT").is_none() {
        match instance::claim(&paths.instance_file(), &req.to_args()) {
            Start::HandedOver => {
                println!("Opened in the Cocoon window that was already running.");
                return Ok(());
            }
            Start::First(l) => listener = l,
        }
    }

    let settings = Settings::load(&paths.config);
    #[allow(unused_mut)]
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Cocoon")
        .with_app_id(app::APP_ID)
        .with_inner_size([settings.width.max(420.0), settings.height.max(420.0)])
        .with_min_inner_size([380.0, 380.0])
        .with_drag_and_drop(true);
    // Linux takes the window's icon from the desktop file.
    #[cfg(not(target_os = "linux"))]
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/cocoon-256.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, ..Default::default() };
    let creator: eframe::AppCreator<'_> = Box::new(move |cc| Ok(Box::new(Exit(App::new(cc, req, listener), cc.egui_ctx.clone()))));
    run(options, creator)
}

/// Saves the window size and stops conversions when the window closes.
struct Exit(App, egui::Context);

impl eframe::App for Exit {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.0.on_exit(&self.1);
    }
}

#[cfg(not(target_os = "macos"))]
fn run(options: eframe::NativeOptions, app: eframe::AppCreator<'_>) -> eframe::Result {
    eframe::run_native("Cocoon", options, app)
}

/// On a Mac the event loop is made here, so files opened from the Finder can be listened
/// for before it starts.
#[cfg(target_os = "macos")]
fn run(options: eframe::NativeOptions, app: eframe::AppCreator<'_>) -> eframe::Result {
    let event_loop = winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event().build()?;
    if !mac_open::install() {
        eprintln!("cocoon: opening files from the Finder isn't available");
    }
    let mut window = eframe::create_native("Cocoon", options, app, &event_loop);
    event_loop.run_app(&mut window)?;
    Ok(())
}

mod check;
