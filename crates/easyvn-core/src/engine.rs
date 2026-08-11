//! Visual novel engine identification.

use serde::{Deserialize, Serialize};

/// Engines EasyVN can detect. The serialized strings are stable vocabulary
/// shared by recipes, so renames here are breaking changes for the recipe repo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Engine {
    /// 吉里吉里2 / Kirikiri Z — `.xp3` archives.
    #[serde(rename = "kirikiri")]
    Kirikiri,
    /// VisualArt's RealLive (Key label games) — `Gameexe.ini` / `Seen.txt`.
    #[serde(rename = "reallive")]
    RealLive,
    /// NScripter — `nscript.dat` / `arc.nsa` / `0.txt`.
    #[serde(rename = "nscripter")]
    NScripter,
    /// VisualArt's SiglusEngine — `SiglusEngine.exe` / `*.pck`.
    #[serde(rename = "siglus")]
    Siglus,
    /// YU-RIS — `*.ybn` script packs.
    #[serde(rename = "yu-ris")]
    YuRis,
    /// CatSystem2 — `*.int` archives.
    #[serde(rename = "catsystem2")]
    CatSystem2,
    /// Artemis Engine — `*.pfs` archives.
    #[serde(rename = "artemis")]
    Artemis,
    /// Ren'Py — `renpy/` directory / `*.rpyc`.
    #[serde(rename = "renpy")]
    RenPy,
    /// Unity — `UnityPlayer.dll` / `*_Data/` directory.
    #[serde(rename = "unity")]
    Unity,
    /// Ethornell (BGI) — `BGI.exe`.
    #[serde(rename = "ethornell")]
    Ethornell,
    /// No signature matched.
    #[serde(rename = "unknown")]
    Unknown,
}
