//! Wine bottle preparation plans.
//!
//! Pure data: a [`WinePlan`] describes *what* a Wine backend must do to
//! prepare a per-game bottle, without doing anything. Execution is the
//! macOS backend's job (M2+); keeping the plan pure means it is testable on
//! any platform and reviewable in diffs.

use crate::{WineArch, WineConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One ordered preparation/launch step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "step")]
pub enum WineStep {
    /// Bottle creation (wineboot-equivalent) with the target Windows version.
    CreateBottle { arch: WineArch, windows: String },
    /// One winetricks invocation carrying the recipe's verbs.
    Winetricks { verbs: Vec<String> },
    /// Registry DLL overrides, e.g. `quartz` = `native,builtin`.
    DllOverrides { overrides: BTreeMap<String, String> },
    /// Launch the game inside the prepared bottle.
    Launch { exe: String, args: Vec<String> },
}

/// Everything a backend needs to prepare and launch, derived from a
/// [`WineConfig`]. The backend only translates this into process calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WinePlan {
    /// Environment applied to every step: `WINEARCH`, `LANG`/`LC_ALL` for the
    /// locale, `WINEDLLOVERRIDES`, plus any recipe-level extras.
    pub env: BTreeMap<String, String>,
    pub steps: Vec<WineStep>,
}

impl WinePlan {
    /// Build the plan for one game. `exe` is the game's main executable as
    /// seen from the game directory; the backend maps it into the prefix.
    pub fn from_config(config: &WineConfig, exe: &str, args: &[String]) -> Self {
        let mut env = BTreeMap::new();
        env.insert("WINEARCH".into(), config.arch.as_str().to_string());
        if let Some(locale) = &config.locale {
            // `ja-JP` -> `ja_JP.UTF-8`
            let lang = format!("{}.UTF-8", locale.replace('-', "_"));
            env.insert("LANG".into(), lang.clone());
            env.insert("LC_ALL".into(), lang);
        }
        if !config.dll_overrides.is_empty() {
            let joined = config
                .dll_overrides
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(";");
            env.insert("WINEDLLOVERRIDES".into(), joined);
        }
        for (k, v) in &config.env {
            env.insert(k.clone(), v.clone());
        }

        let mut steps = vec![WineStep::CreateBottle {
            arch: config.arch,
            windows: config.windows.clone(),
        }];
        if !config.winetricks.is_empty() {
            steps.push(WineStep::Winetricks {
                verbs: config.winetricks.clone(),
            });
        }
        if !config.dll_overrides.is_empty() {
            steps.push(WineStep::DllOverrides {
                overrides: config.dll_overrides.clone(),
            });
        }
        steps.push(WineStep::Launch {
            exe: exe.into(),
            args: args.to_vec(),
        });
        Self { env, steps }
    }
}

impl WineArch {
    pub fn as_str(self) -> &'static str {
        match self {
            WineArch::Win32 => "win32",
            WineArch::Win64 => "win64",
        }
    }
}
