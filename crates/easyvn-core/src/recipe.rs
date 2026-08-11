//! Recipe model: per-game / per-engine / template environment configuration.
//!
//! Recipes are plain YAML files living in this repository under `recipes/`.
//! They only ever contain *configuration* — no game content, no DRM
//! circumvention. That is a hard project rule, not an implementation detail.

use crate::{Backend, Engine};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    /// Unique kebab-case id, e.g. `engine-kirikiri` or `game-hamidashi-creative`.
    pub id: String,
    pub kind: RecipeKind,
    /// Human-readable title, e.g. `Kirikiri (吉里吉里) 通用`.
    pub title: String,
    #[serde(default, rename = "match")]
    pub match_rule: MatchRule,
    pub backend: Backend,
    #[serde(default)]
    pub wine: Option<WineConfig>,
    #[serde(default)]
    pub vm: Option<VmConfig>,
    /// Save-data paths relative to the game directory, for backup/sync.
    #[serde(default)]
    pub saves: Vec<String>,
    #[serde(default)]
    pub hooks: Hooks,
    #[serde(default)]
    pub known_issues: Vec<String>,
    #[serde(default)]
    pub notes: String,
    /// Evidence links: crash reports, compatibility notes, upstream docs.
    #[serde(default)]
    pub sources: Vec<String>,
    pub status: Status,
}

impl Recipe {
    pub fn from_yaml(text: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(text)
    }

    /// Load every `*.yaml` / `*.yml` recipe under `dir`, recursively.
    /// Any parse error aborts with the offending path — recipes ship with the
    /// app, so a broken one must fail CI loudly rather than be skipped.
    pub fn load_dir(dir: &Path) -> Result<Vec<Recipe>, LoadError> {
        let mut paths = Vec::new();
        collect_yaml(dir, &mut paths).map_err(LoadError::Io)?;
        paths.sort();
        let mut out = Vec::with_capacity(paths.len());
        for path in paths {
            let text = fs::read_to_string(&path).map_err(LoadError::Io)?;
            out.push(Self::from_yaml(&text).map_err(|e| LoadError::Yaml(path.clone(), e))?);
        }
        Ok(out)
    }
}

fn collect_yaml(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_yaml(&path, out)?;
        } else if path.extension().is_some_and(|e| {
            let e = e.to_string_lossy();
            e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml")
        }) {
            out.push(path);
        }
    }
    Ok(())
}

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Yaml(PathBuf, serde_yaml::Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::Yaml(path, e) => write!(f, "yaml error in {}: {e}", path.display()),
        }
    }
}

impl std::error::Error for LoadError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecipeKind {
    /// Matches an engine family; overridden by game recipes.
    Engine,
    /// Matches one specific title; highest priority.
    Game,
    /// Picked manually by the user (e.g. legacy Win9x fallback).
    Template,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchRule {
    #[serde(default)]
    pub engine: Option<Engine>,
    /// Main executable file name, e.g. `hamidashi_cn.exe`.
    #[serde(default)]
    pub exe: Option<String>,
    /// VNDB id, e.g. `v12345`.
    #[serde(default)]
    pub vndb: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WineConfig {
    #[serde(default)]
    pub arch: WineArch,
    #[serde(default = "default_windows")]
    pub windows: String,
    /// e.g. `ja-JP`. Many titles mojibake or refuse to start otherwise.
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub winetricks: Vec<String>,
    #[serde(default)]
    pub dll_overrides: BTreeMap<String, String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

impl Default for WineConfig {
    fn default() -> Self {
        Self {
            arch: WineArch::default(),
            windows: default_windows(),
            locale: None,
            winetricks: Vec::new(),
            dll_overrides: BTreeMap::new(),
            env: BTreeMap::new(),
        }
    }
}

fn default_windows() -> String {
    "win10".into()
}

/// Bottle architecture. Note: CrossOver 27+ only supports 64-bit bottles;
/// 32-bit games must rely on WoW64 inside a win64 bottle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WineArch {
    Win32,
    #[default]
    Win64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmConfig {
    /// e.g. `winxp-x86`, `win98-x86`, `win11-arm`.
    pub os: String,
    #[serde(default)]
    pub ram_mb: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Hooks {
    #[serde(default)]
    pub texthooker: TextHooker,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextHooker {
    Agent,
    Lunahook,
    Textractor,
    #[default]
    None,
}

/// How much real-world evidence a recipe carries. Shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Untested,
    CommunityReported,
    Tested,
}
