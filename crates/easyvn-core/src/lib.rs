//! EasyVN core library: engine detection, recipe model, backend vocabulary.
//!
//! This crate is platform-agnostic by design. The macOS-specific parts
//! (Wine bottle management, VM control) live in the desktop app, not here.

mod backend;
mod detect;
mod engine;
mod recipe;
mod resolve;
mod wine;

pub use backend::Backend;
pub use detect::{detect, Confidence, Detection};
pub use engine::Engine;
pub use recipe::{
    Hooks, LoadError, MatchRule, Recipe, RecipeKind, Status, TextHooker, VmConfig, WineArch,
    WineConfig,
};
pub use resolve::{resolve, Resolution, ResolutionSource};
pub use wine::{WinePlan, WineStep};
