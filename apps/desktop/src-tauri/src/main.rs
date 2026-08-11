//! EasyVN desktop shell.
//!
//! All real logic lives in `easyvn-core`; these commands are thin adapters.
//! The actual Wine/VM execution backends are macOS-only and land in M2;
//! until then the UI exposes engine detection and recipe resolution, and the
//! launch button stays disabled on purpose.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use easyvn_core as core;
use std::path::{Path, PathBuf};

#[tauri::command]
fn detect_game(path: String) -> Vec<core::Detection> {
    core::detect(Path::new(&path))
}

#[tauri::command]
fn list_recipes() -> Result<Vec<core::Recipe>, String> {
    core::Recipe::load_dir(&recipes_dir()).map_err(|e| e.to_string())
}

#[tauri::command]
fn resolve_game(path: String) -> Result<core::Resolution, String> {
    let recipes = core::Recipe::load_dir(&recipes_dir()).map_err(|e| e.to_string())?;
    Ok(core::resolve(Path::new(&path), &recipes))
}

/// Recipes ship inside the app bundle in production; during development we
/// read them straight from the repository so recipe edits need no rebuild.
/// EASYVN_RECIPES_DIR overrides both.
fn recipes_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("EASYVN_RECIPES_DIR") {
        return PathBuf::from(dir);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            detect_game,
            list_recipes,
            resolve_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running EasyVN");
}
