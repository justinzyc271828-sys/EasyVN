//! Runtime backends: how a game actually gets executed.

use serde::{Deserialize, Serialize};

/// The serialized strings are stable recipe vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Backend {
    /// Wine/CrossOver bottle — the workhorse for post-2005 Windows titles.
    #[serde(rename = "wine")]
    Wine,
    /// UTM/QEMU x86 emulation running Win9x/XP — the only realistic way for
    /// 2000s-era titles with 16-bit installers.
    #[serde(rename = "utm-x86")]
    UtmX86,
    /// Windows 11 ARM VM (Parallels/UTM) — maximum compatibility, heaviest.
    #[serde(rename = "win11-arm-vm")]
    Win11ArmVm,
    /// krkrsdl2 native Kirikiri runtime. Its upstream explicitly does not
    /// support unmodified commercial games — legally safe uses only.
    #[serde(rename = "krkrsdl2")]
    KrkrSdl2,
    /// ONScripter-EN native NScripter runtime.
    #[serde(rename = "onscripter")]
    ONScripter,
}
