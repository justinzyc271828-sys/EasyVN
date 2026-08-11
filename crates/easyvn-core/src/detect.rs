//! Heuristic engine detection from a game's install directory.
//!
//! Rules are evidence-based and deliberately conservative: every detection
//! records the files or directories that made it fire, so the UI can show
//! *why* a title was classified the way it was. Unknown is a fine answer —
//! a wrong confident answer is worse than none.

use crate::Engine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// How far below the install directory we look for signature files.
const MAX_DEPTH: u8 = 2;
/// How many evidence entries each rule keeps.
const MAX_EVIDENCE: usize = 3;

/// One engine candidate, with the evidence that supports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detection {
    pub engine: Engine,
    pub confidence: Confidence,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

/// Scan `game_dir` and return engine candidates, best first.
pub fn detect(game_dir: &Path) -> Vec<Detection> {
    let mut files = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    collect(game_dir, "", 0, &mut files, &mut dirs);

    let mut out = Vec::new();

    // Kirikiri: xp3 archives are a near-certain signature.
    if let Some(ev) = find_ext(&files, ".xp3") {
        out.push(hit(Engine::Kirikiri, Confidence::High, ev));
    }

    // RealLive: Gameexe.ini is the interpreter config; Seen.txt alone is weaker.
    if has(&files, "gameexe.ini") {
        let mut ev = vec!["gameexe.ini".to_string()];
        if has(&files, "seen.txt") {
            ev.push("seen.txt".into());
        }
        out.push(hit(Engine::RealLive, Confidence::High, ev));
    } else if has(&files, "seen.txt") {
        out.push(hit(
            Engine::RealLive,
            Confidence::Medium,
            vec!["seen.txt".into()],
        ));
    }

    // NScripter: any of the classic script/archive names.
    for sig in ["nscript.dat", "arc.nsa", "0.txt"] {
        if has(&files, sig) {
            out.push(hit(Engine::NScripter, Confidence::High, vec![sig.into()]));
            break;
        }
    }

    // Siglus: the engine exe is certain; bare .pck packs are weaker.
    if has(&files, "siglusengine.exe") {
        out.push(hit(
            Engine::Siglus,
            Confidence::High,
            vec!["siglusengine.exe".into()],
        ));
    } else if let Some(ev) = find_ext(&files, ".pck") {
        out.push(hit(Engine::Siglus, Confidence::Medium, ev));
    }

    // YU-RIS / CatSystem2 / Artemis: archive extensions, medium confidence.
    if let Some(ev) = find_ext(&files, ".ybn") {
        out.push(hit(Engine::YuRis, Confidence::Medium, ev));
    }
    if let Some(ev) = find_ext(&files, ".int") {
        out.push(hit(Engine::CatSystem2, Confidence::Medium, ev));
    }
    if let Some(ev) = find_ext(&files, ".pfs") {
        out.push(hit(Engine::Artemis, Confidence::Medium, ev));
    }

    // Ren'Py: its runtime directory is certain; loose .rpyc files are weaker.
    if dirs.contains("renpy") {
        out.push(hit(Engine::RenPy, Confidence::High, vec!["renpy/".into()]));
    } else if let Some(ev) = find_ext(&files, ".rpyc") {
        out.push(hit(Engine::RenPy, Confidence::Medium, ev));
    }

    // Unity: player dll or a *_Data directory next to the exe.
    let unity_dll = find_matching(&files, |f| f.ends_with("unityplayer.dll"));
    let unity_data: Vec<String> = dirs
        .iter()
        .filter(|d| d.ends_with("_data"))
        .take(MAX_EVIDENCE)
        .cloned()
        .collect();
    if !unity_dll.is_empty() || !unity_data.is_empty() {
        out.push(hit(
            Engine::Unity,
            Confidence::High,
            [unity_dll, unity_data].concat(),
        ));
    }

    // Ethornell (BGI): branded exe name.
    if has(&files, "bgi.exe") {
        out.push(hit(
            Engine::Ethornell,
            Confidence::Medium,
            vec!["bgi.exe".into()],
        ));
    }

    out.sort_by(|a, b| {
        b.confidence
            .cmp(&a.confidence)
            .then(a.engine.cmp(&b.engine))
    });
    out
}

fn hit(engine: Engine, confidence: Confidence, evidence: Vec<String>) -> Detection {
    Detection {
        engine,
        confidence,
        evidence,
    }
}

/// True when a signature file name exists at any scanned depth.
fn has(files: &BTreeSet<String>, name: &str) -> bool {
    files.iter().any(|f| f.rsplit('/').next() == Some(name))
}

fn find_ext(files: &BTreeSet<String>, ext: &str) -> Option<Vec<String>> {
    let ev = find_matching(files, |f| f.ends_with(ext));
    (!ev.is_empty()).then_some(ev)
}

fn find_matching(files: &BTreeSet<String>, pred: impl Fn(&str) -> bool) -> Vec<String> {
    files
        .iter()
        .filter(|f| pred(f.as_str()))
        .take(MAX_EVIDENCE)
        .cloned()
        .collect()
}

/// Record every file/dir name (lowercase, `/`-joined relative path) up to
/// `MAX_DEPTH` levels below `dir`.
fn collect(
    dir: &Path,
    rel: &str,
    depth: u8,
    files: &mut BTreeSet<String>,
    dirs: &mut BTreeSet<String>,
) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let path = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            dirs.insert(path.clone());
            if depth < MAX_DEPTH {
                collect(&entry.path(), &path, depth + 1, files, dirs);
            }
        } else if ft.is_file() {
            files.insert(path);
        }
    }
}
