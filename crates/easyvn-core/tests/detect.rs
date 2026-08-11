use easyvn_core::{detect, Confidence, Engine};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn touch(dir: &Path, rel: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, b"").unwrap();
}

fn game_dir(files: &[&str], dirs: &[&str]) -> TempDir {
    let d = TempDir::new().unwrap();
    for f in files {
        touch(d.path(), f);
    }
    for dir in dirs {
        fs::create_dir_all(d.path().join(dir)).unwrap();
    }
    d
}

fn has_hit(hits: &[easyvn_core::Detection], engine: Engine, min: Confidence) -> bool {
    hits.iter()
        .any(|h| h.engine == engine && h.confidence >= min)
}

#[test]
fn detects_kirikiri_by_xp3() {
    let d = game_dir(&["data.xp3", "patch.xp2", "game.exe"], &[]);
    let hits = detect(d.path());
    assert!(has_hit(&hits, Engine::Kirikiri, Confidence::High));
    let h = hits.iter().find(|h| h.engine == Engine::Kirikiri).unwrap();
    assert!(h.evidence.iter().any(|e| e == "data.xp3"));
}

#[test]
fn detects_kirikiri_two_levels_down() {
    let d = game_dir(&["content/pack/data.xp3"], &[]);
    assert!(has_hit(
        &detect(d.path()),
        Engine::Kirikiri,
        Confidence::High
    ));
}

#[test]
fn file_names_are_case_insensitive() {
    let d = game_dir(&["DATA.XP3"], &[]);
    assert!(has_hit(
        &detect(d.path()),
        Engine::Kirikiri,
        Confidence::High
    ));
}

#[test]
fn detects_reallive() {
    let d = game_dir(&["Gameexe.ini", "Seen.txt", "reallive.exe"], &[]);
    assert!(has_hit(
        &detect(d.path()),
        Engine::RealLive,
        Confidence::High
    ));
}

#[test]
fn seen_txt_alone_is_only_medium() {
    let d = game_dir(&["seen.txt"], &[]);
    let hits = detect(d.path());
    assert!(has_hit(&hits, Engine::RealLive, Confidence::Medium));
    assert!(!has_hit(&hits, Engine::RealLive, Confidence::High));
}

#[test]
fn detects_nscripter() {
    for sig in ["nscript.dat", "arc.nsa", "0.txt"] {
        let d = game_dir(&[sig], &[]);
        assert!(
            has_hit(&detect(d.path()), Engine::NScripter, Confidence::High),
            "sig {sig}"
        );
    }
}

#[test]
fn detects_siglus_exe_vs_pck() {
    let strong = game_dir(&["SiglusEngine.exe"], &[]);
    assert!(has_hit(
        &detect(strong.path()),
        Engine::Siglus,
        Confidence::High
    ));
    let weak = game_dir(&["scene.pck"], &[]);
    let hits = detect(weak.path());
    assert!(has_hit(&hits, Engine::Siglus, Confidence::Medium));
    assert!(!has_hit(&hits, Engine::Siglus, Confidence::High));
}

#[test]
fn detects_renpy_by_directory() {
    let d = game_dir(&["renpy/common/00console.rpy"], &["renpy"]);
    assert!(has_hit(&detect(d.path()), Engine::RenPy, Confidence::High));
}

#[test]
fn detects_unity_by_data_dir() {
    let d = game_dir(&["game.exe"], &["game_Data"]);
    assert!(has_hit(&detect(d.path()), Engine::Unity, Confidence::High));
}

#[test]
fn detects_archive_engines_at_medium() {
    let cases = [
        ("script.ybn", Engine::YuRis),
        ("scene.int", Engine::CatSystem2),
        ("data.pfs", Engine::Artemis),
    ];
    for (file, engine) in cases {
        let d = game_dir(&[file], &[]);
        assert!(
            has_hit(&detect(d.path()), engine, Confidence::Medium),
            "file {file}"
        );
    }
}

#[test]
fn empty_dir_yields_nothing() {
    let d = game_dir(&[], &[]);
    assert!(detect(d.path()).is_empty());
}

#[test]
fn multiple_engines_sorted_by_confidence() {
    let d = game_dir(&["data.xp3", "scene.pck"], &[]);
    let hits = detect(d.path());
    assert!(hits.len() >= 2);
    assert_eq!(hits[0].confidence, Confidence::High);
    assert_eq!(hits[0].engine, Engine::Kirikiri);
}
