//! The outside programs Cocoon uses — FFmpeg for video and sound, LibreOffice for office
//! files — how they are found on each system, and how they are run so a Stop ends them.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::jobs::{Cancelled, Ctl, Failed, Fail};

fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

/// Folders next to Cocoon's own program where a bundled tool may sit.
fn beside_me() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(me) = std::env::current_exe() {
        let me = me.canonicalize().unwrap_or(me);
        if let Some(dir) = me.parent() {
            out.push(dir.to_path_buf());
            out.push(dir.join("tools"));
            // Inside a Mac app: Contents/MacOS/cocoon -> Contents/Resources/tools
            out.push(dir.join("../Resources/tools"));
            // The Linux package: /usr/bin/cocoon -> /usr/lib/cocoon
            out.push(dir.join("../lib/cocoon"));
        }
    }
    out
}

fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(exe(name))).find(|p| p.is_file())
}

fn find_tool(name: &str, env: &str, extra: &[&str]) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(env) {
        let p = PathBuf::from(p);
        return p.is_file().then_some(p);
    }
    for dir in beside_me() {
        let p = dir.join(exe(name));
        if p.is_file() {
            return Some(p);
        }
    }
    if let Some(p) = on_path(name) {
        return Some(p);
    }
    extra.iter().map(PathBuf::from).find(|p| p.is_file())
}

/// FFmpeg: the copy that came with Cocoon, else the system's.
pub fn ffmpeg() -> Option<&'static Path> {
    static F: OnceLock<Option<PathBuf>> = OnceLock::new();
    F.get_or_init(|| find_tool("ffmpeg", "COCOON_FFMPEG", &["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"])).as_deref()
}

pub fn ffprobe() -> Option<&'static Path> {
    static F: OnceLock<Option<PathBuf>> = OnceLock::new();
    F.get_or_init(|| {
        if let Some(f) = std::env::var_os("COCOON_FFMPEG") {
            let p = PathBuf::from(f).with_file_name(exe("ffprobe"));
            if p.is_file() {
                return Some(p);
            }
        }
        find_tool("ffprobe", "COCOON_FFPROBE", &["/opt/homebrew/bin/ffprobe", "/usr/local/bin/ffprobe"])
    })
    .as_deref()
}

/// LibreOffice's converter, wherever each system puts it.
pub fn soffice() -> Option<&'static Path> {
    static F: OnceLock<Option<PathBuf>> = OnceLock::new();
    F.get_or_init(|| {
        if let Some(p) = std::env::var_os("COCOON_SOFFICE") {
            let p = PathBuf::from(p);
            return p.is_file().then_some(p);
        }
        if let Some(p) = on_path("soffice").or_else(|| on_path("libreoffice")) {
            return Some(p);
        }
        let mut places: Vec<PathBuf> = Vec::new();
        if cfg!(target_os = "macos") {
            places.push("/Applications/LibreOffice.app/Contents/MacOS/soffice".into());
            if let Some(h) = dirs::home_dir() {
                places.push(h.join("Applications/LibreOffice.app/Contents/MacOS/soffice"));
            }
        } else if cfg!(windows) {
            for var in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
                if let Some(pf) = std::env::var_os(var) {
                    places.push(PathBuf::from(pf).join("LibreOffice").join("program").join("soffice.exe"));
                }
            }
        } else {
            places.extend(["/usr/lib/libreoffice/program/soffice", "/opt/libreoffice/program/soffice", "/snap/bin/libreoffice"].map(PathBuf::from));
            // The versioned folders the download from the LibreOffice site installs to.
            if let Ok(rd) = std::fs::read_dir("/opt") {
                for e in rd.flatten() {
                    if e.file_name().to_string_lossy().starts_with("libreoffice") {
                        places.push(e.path().join("program/soffice"));
                    }
                }
            }
        }
        places.into_iter().find(|p| p.is_file())
    })
    .as_deref()
}

pub const LIBREOFFICE_URL: &str = "https://www.libreoffice.org/download/download-libreoffice/";

/// A command that never flashes a console window on Windows.
pub fn command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c.stdin(Stdio::null());
    c
}

fn tool_name(program: &Path) -> String {
    program.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "The tool".into())
}

/// Runs a tool to the end, polling so a Stop ends it. Returns what it printed. `on_line` sees
/// each line of its standard output as it comes (FFmpeg's progress).
pub fn run(ctl: &Ctl, mut cmd: Command, timeout: Duration, mut on_line: impl FnMut(&str)) -> Result<String, Fail> {
    ctl.check()?;
    let program = PathBuf::from(cmd.get_program());
    let name = tool_name(&program);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| Failed::new(format!("Couldn't start {name}: {e}")))?;
    let stderr = child.stderr.take();
    let err_text = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut e) = stderr {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let stdout = child.stdout.take();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let out_thread = std::thread::spawn(move || {
        if let Some(o) = stdout {
            for line in BufReader::new(o).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        }
    });
    let started = Instant::now();
    let mut out = String::new();
    let status = loop {
        while let Ok(line) = rx.try_recv() {
            on_line(&line);
            out.push_str(&line);
            out.push('\n');
        }
        if let Some(st) = child.try_wait().map_err(|e| Failed::new(e.to_string()))? {
            break st;
        }
        if ctl.cancelled() || started.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            if ctl.cancelled() {
                return Err(Cancelled.into());
            }
            return Err(Failed::new(format!("{name} took too long and was stopped")).into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let _ = out_thread.join();
    while let Ok(line) = rx.try_recv() {
        on_line(&line);
        out.push_str(&line);
        out.push('\n');
    }
    let err = err_text.join().unwrap_or_default();
    if !status.success() {
        let last = err
            .lines()
            .chain(out.lines())
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .next_back()
            .map(str::to_string)
            .unwrap_or_else(|| format!("exit code {}", status.code().unwrap_or(-1)));
        return Err(Failed::new(format!("{name} failed: {last}")).into());
    }
    if out.is_empty() { Ok(err) } else { Ok(out) }
}

/// A `file://` address for a folder, as LibreOffice wants it.
pub fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from("file://");
    if !s.starts_with('/') {
        url.push('/');
    }
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' => url.push(b as char),
            _ => url.push_str(&format!("%{b:02X}")),
        }
    }
    url
}

#[cfg(test)]
mod tests {
    #[test]
    fn urls() {
        assert_eq!(super::file_url(std::path::Path::new("/home/a b/x")), "file:///home/a%20b/x");
        assert_eq!(super::file_url(std::path::Path::new("C:\\Users\\me")), "file:///C:/Users/me");
    }
}
