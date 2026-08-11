//! Recipe resolution: game recipe > engine recipe > built-in default.
//!
//! Templates never match automatically — the user picks one explicitly.
//! VNDB ids cannot be derived from a bare install directory, so `match.vndb`
//! only applies once game metadata is wired up; today resolution by directory
//! uses exe names (game recipes) and detected engines (engine recipes).

use crate::{detect, Detection, Recipe, RecipeKind};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// The outcome of resolving a game directory against the recipe library.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolution {
    /// Engine candidates found in the directory, best first.
    pub detections: Vec<Detection>,
    /// The matched recipe. `None` means the built-in default applies.
    pub recipe: Option<Recipe>,
    pub source: ResolutionSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResolutionSource {
    /// A `kind: game` recipe matched the main exe name.
    Game,
    /// A `kind: engine` recipe matched the best detection.
    Engine,
    /// Nothing matched; the app falls back to its built-in default
    /// (wine + win64 + win10 + ja-JP locale).
    Default,
}

/// Resolve which recipe governs `game_dir`.
pub fn resolve(game_dir: &Path, recipes: &[Recipe]) -> Resolution {
    let detections = detect(game_dir);
    let exes = list_exes(game_dir);

    // 1) Game recipes win: match by main exe file name (case-insensitive).
    for recipe in recipes.iter().filter(|r| r.kind == RecipeKind::Game) {
        if let Some(want) = &recipe.match_rule.exe {
            if exes.iter().any(|have| have == &want.to_lowercase()) {
                return Resolution {
                    detections,
                    recipe: Some(recipe.clone()),
                    source: ResolutionSource::Game,
                };
            }
        }
    }

    // 2) Engine recipes: first detection (already sorted best-first) that
    //    has a matching recipe.
    for detection in &detections {
        if let Some(recipe) = recipes
            .iter()
            .find(|r| r.kind == RecipeKind::Engine && r.match_rule.engine == Some(detection.engine))
        {
            return Resolution {
                detections,
                recipe: Some(recipe.clone()),
                source: ResolutionSource::Engine,
            };
        }
    }

    // 3) Built-in default, represented by the absence of a recipe.
    Resolution {
        detections,
        recipe: None,
        source: ResolutionSource::Default,
    }
}

/// Lowercase `*.exe` basenames, one level below `game_dir` at most.
fn list_exes(game_dir: &Path) -> Vec<String> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_dir() {
                if depth < 1 {
                    walk(&entry.path(), depth + 1, out);
                }
            } else if ft.is_file() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".exe") {
                    out.push(name);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(game_dir, 0, &mut out);
    out.sort();
    out.dedup();
    out
}
