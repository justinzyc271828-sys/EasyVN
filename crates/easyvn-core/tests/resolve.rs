use easyvn_core::{
    resolve, Backend, Engine, MatchRule, Recipe, RecipeKind, ResolutionSource, Status,
};
use std::fs;
use tempfile::TempDir;

fn game_dir(files: &[&str]) -> TempDir {
    let d = TempDir::new().unwrap();
    for f in files {
        let p = d.path().join(f);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b"").unwrap();
    }
    d
}

fn engine_recipe(id: &str, engine: Engine) -> Recipe {
    Recipe {
        id: id.into(),
        kind: RecipeKind::Engine,
        title: id.into(),
        match_rule: MatchRule {
            engine: Some(engine),
            exe: None,
            vndb: None,
        },
        backend: Backend::Wine,
        wine: None,
        vm: None,
        saves: vec![],
        hooks: Default::default(),
        known_issues: vec![],
        notes: String::new(),
        sources: vec![],
        status: Status::Untested,
    }
}

fn game_recipe(id: &str, exe: &str) -> Recipe {
    Recipe {
        match_rule: MatchRule {
            engine: None,
            exe: Some(exe.into()),
            vndb: None,
        },
        kind: RecipeKind::Game,
        ..engine_recipe(id, Engine::Unknown)
    }
}

#[test]
fn game_recipe_beats_engine_recipe() {
    let d = game_dir(&["data.xp3", "hamidashi_cn.exe"]);
    let recipes = vec![
        engine_recipe("engine-kirikiri", Engine::Kirikiri),
        game_recipe("game-hamidashi-creative", "hamidashi_cn.exe"),
    ];
    let res = resolve(d.path(), &recipes);
    assert_eq!(res.source, ResolutionSource::Game);
    assert_eq!(res.recipe.unwrap().id, "game-hamidashi-creative");
}

#[test]
fn exe_match_is_case_insensitive() {
    let d = game_dir(&["HAMIDASHI_CN.EXE"]);
    let recipes = vec![game_recipe("game-hamidashi-creative", "hamidashi_cn.exe")];
    assert_eq!(resolve(d.path(), &recipes).source, ResolutionSource::Game);
}

#[test]
fn engine_recipe_falls_back_from_detection() {
    let d = game_dir(&["data.xp3", "other.exe"]);
    let recipes = vec![
        engine_recipe("engine-kirikiri", Engine::Kirikiri),
        game_recipe("game-nope", "nope.exe"),
    ];
    let res = resolve(d.path(), &recipes);
    assert_eq!(res.source, ResolutionSource::Engine);
    assert_eq!(res.recipe.unwrap().id, "engine-kirikiri");
}

#[test]
fn no_match_yields_default() {
    let d = game_dir(&["readme.txt"]);
    let recipes = vec![engine_recipe("engine-kirikiri", Engine::Kirikiri)];
    let res = resolve(d.path(), &recipes);
    assert_eq!(res.source, ResolutionSource::Default);
    assert!(res.recipe.is_none());
}

#[test]
fn exe_found_one_level_down() {
    let d = game_dir(&["bin/hamidashi_cn.exe"]);
    let recipes = vec![game_recipe("game-hamidashi-creative", "hamidashi_cn.exe")];
    assert_eq!(resolve(d.path(), &recipes).source, ResolutionSource::Game);
}

#[test]
fn resolution_is_serializable_for_tauri() {
    let d = game_dir(&["data.xp3"]);
    let res = resolve(d.path(), &[]);
    let json = serde_json::to_string(&res).unwrap();
    assert!(json.contains("\"source\":\"default\""));
    assert!(json.contains("\"engine\":\"kirikiri\""));
}
