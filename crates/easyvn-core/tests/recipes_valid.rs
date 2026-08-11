//! Guard rail for the recipe library: every YAML in `recipes/` must parse,
//! have a unique id, and satisfy the structural rules that the app relies on.
//! Runs in CI on every PR, so a broken recipe can never merge.

use easyvn_core::{Backend, Recipe, RecipeKind};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn recipes_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

#[test]
fn all_recipes_parse_and_are_consistent() {
    let root = recipes_root();
    let recipes = Recipe::load_dir(&root).expect("recipes dir must load cleanly");
    assert!(
        recipes.len() >= 6,
        "expected the initial recipe set, got {}",
        recipes.len()
    );

    let mut ids = BTreeSet::new();
    for r in &recipes {
        assert!(ids.insert(&r.id), "duplicate recipe id: {}", r.id);
        assert!(!r.title.trim().is_empty(), "{}: empty title", r.id);

        match r.kind {
            RecipeKind::Game => assert!(
                r.match_rule.exe.is_some() || r.match_rule.vndb.is_some(),
                "{}: a game recipe needs match.exe or match.vndb",
                r.id
            ),
            RecipeKind::Engine => assert!(
                r.match_rule.engine.is_some(),
                "{}: an engine recipe needs match.engine",
                r.id
            ),
            RecipeKind::Template => {}
        }

        match r.backend {
            Backend::Wine => assert!(
                r.wine.is_some(),
                "{}: wine backend needs a wine config",
                r.id
            ),
            Backend::UtmX86 | Backend::Win11ArmVm => {
                assert!(r.vm.is_some(), "{}: vm backend needs a vm config", r.id)
            }
            Backend::KrkrSdl2 | Backend::ONScripter => {}
        }
    }
}
