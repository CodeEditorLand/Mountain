//! # LibraryMountain::Command::LanguageFeature::Commands: wire-bound language-feature commands
//!
//! ## Contract
//!
//! - Declares the six `#[tauri::command]` shells: `MountainProvideCodeActions`,
//!   `MountainProvideCompletions`, `MountainProvideDefinition`,
//!   `MountainProvideDocumentHighlights`, `MountainProvideHover` and
//!   `MountainProvideReferences`.
//! - Each command is a thin shell delegating to the matching
//!   `Providers::<Name>::Provide*Impl` function.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// `#[tauri::command]` that returns code actions for a range or selection.
pub mod MountainProvideCodeActions;

/// `#[tauri::command]` that returns completions at a position.
pub mod MountainProvideCompletions;

/// `#[tauri::command]` that returns go-to-definition locations.
pub mod MountainProvideDefinition;

/// `#[tauri::command]` that returns document highlights for a position.
pub mod MountainProvideDocumentHighlights;

/// `#[tauri::command]` that returns hover information at a position.
pub mod MountainProvideHover;

/// `#[tauri::command]` that returns references for a position.
pub mod MountainProvideReferences;
