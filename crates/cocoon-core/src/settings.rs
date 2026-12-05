//! Where Cocoon keeps things, and what it remembers: the last format and options per kind of
//! file, where results go, the window size and the look. The file is the same one Cocoon 1.x
//! used on Linux (~/.config/cocoon/settings.json), so choices carry over.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::formats::{Kind, Opt};

pub struct Paths {
    pub config: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    /// `COCOON_PROFILE_DIR` keeps everything in one folder (for tests).
    pub fn get() -> Paths {
        if let Some(dir) = std::env::var_os("COCOON_PROFILE_DIR") {
            let dir = PathBuf::from(dir);
            return Paths { config: dir.join("config"), cache: dir.join("cache") };
        }
        let name = if cfg!(target_os = "linux") { "cocoon" } else { "Cocoon" };
        let home = dirs::home_dir().unwrap_or_else(std::env::temp_dir);
        Paths {
            config: dirs::config_dir().unwrap_or_else(|| home.join(".config")).join(name),
            cache: dirs::cache_dir().unwrap_or_else(|| home.join(".cache")).join(name),
        }
    }

    pub fn instance_file(&self) -> PathBuf {
        self.cache.join("instance.json")
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    /// Empty means next to the originals.
    pub outdir: String,
    /// Kind key -> target key.
    pub targets: BTreeMap<String, String>,
    pub options: BTreeMap<String, Value>,
    pub width: f32,
    pub height: f32,
    pub theme: String,
    /// "system", "light" or "dark".
    pub scheme: String,
    /// Empty means the theme's own color.
    pub accent: String,
    /// Anything else in the file is kept as it was.
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
    #[serde(skip)]
    path: PathBuf,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            outdir: String::new(),
            targets: BTreeMap::new(),
            options: Opt::ALL.iter().map(|o| (o.key().to_string(), o.default_value())).collect(),
            width: 760.0,
            height: 620.0,
            theme: "sedge".into(),
            scheme: "system".into(),
            accent: String::new(),
            other: BTreeMap::new(),
            path: PathBuf::new(),
        }
    }
}

impl Settings {
    pub fn load(config_dir: &Path) -> Settings {
        let path = config_dir.join("settings.json");
        let mut s: Settings = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        for o in Opt::ALL {
            s.options.entry(o.key().to_string()).or_insert_with(|| o.default_value());
        }
        // The 1.x picker kept the look in its own file; take it from there the first time.
        if !s.other.contains_key("look_moved") {
            let old = config_dir.parent().map(|d| d.join("io.github.webhookstudios.Cocoon").join("theme.json"));
            if let Some(look) = old.and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) {
                let get = |k: &str| look.get(k).and_then(Value::as_str).map(str::to_string);
                if let Some(t) = get("theme") {
                    s.theme = t;
                }
                if let Some(c) = get("scheme") {
                    s.scheme = c;
                }
                if let Some(a) = get("accent") {
                    s.accent = a;
                }
            }
            s.other.insert("look_moved".into(), Value::Bool(true));
        }
        s.path = path;
        s
    }

    pub fn save(&self) {
        if self.path.as_os_str().is_empty() {
            return;
        }
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_vec_pretty(self) {
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }

    pub fn target_key(&self, kind: Kind) -> Option<&str> {
        self.targets.get(kind.key()).map(String::as_str)
    }

    pub fn outdir(&self) -> Option<PathBuf> {
        (!self.outdir.is_empty()).then(|| PathBuf::from(&self.outdir))
    }
}

/// The options of one group, as plain values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options(pub BTreeMap<String, Value>);

impl Options {
    pub fn from_settings(s: &Settings) -> Options {
        Options(s.options.clone())
    }

    pub fn text(&self, o: Opt) -> String {
        match self.0.get(o.key()) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => o.default_value().as_str().unwrap_or("").to_string(),
        }
    }

    pub fn on(&self, o: Opt) -> bool {
        self.0.get(o.key()).and_then(Value::as_bool).unwrap_or(false)
    }

    pub fn set(&mut self, o: Opt, v: Value) {
        self.0.insert(o.key().to_string(), v);
    }

    /// A number option ("1080", "150"), or None for "original".
    pub fn number(&self, o: Opt) -> Option<u32> {
        self.text(o).parse().ok()
    }
}
