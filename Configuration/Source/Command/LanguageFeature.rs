//! # LibraryMountain::Command::LanguageFeature: Tauri language-feature commands
//!
//! ## Contract
//!
//! - Declares the six wire-bound commands: `MountainProvideCodeActions`,
//!   `MountainProvideCompletions`, `MountainProvideDefinition`,
//!   `MountainProvideDocumentHighlights`, `MountainProvideHover` and
//!   `MountainProvideReferences`.
//! - Each public command is a thin shell delegating to a `pub(super)`
//!   `Provide*Impl` function in its sibling module (`CodeActions`,
//!   `Completions`, `Definition`, `Highlights`, `Hover`, `References`).
//! - `InvokeProvider` resolves the provider and serialises the result;
//!   `Validation` checks a non-empty URI and integer `line`/`character`.
//! - Errors propagate as `Result<Value, String>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//! - The helper modules are `pub(crate)` but their functions are `pub(super)`,
//!   so they are only callable inside `Command::LanguageFeature`.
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

/// Code-actions implementation for `MountainProvideCodeActions`.
pub(crate) mod CodeActions;

/// Completions implementation for `MountainProvideCompletions`.
pub(crate) mod Completions;

/// Go-to-definition implementation for `MountainProvideDefinition`.
pub(crate) mod Definition;

/// Document-highlights implementation for `MountainProvideDocumentHighlights`.
pub(crate) mod Highlights;

/// Hover implementation for `MountainProvideHover`.
pub(crate) mod Hover;

/// References implementation for `MountainProvideReferences`.
pub(crate) mod References;

/// Shared provider invocation and JSON serialisation helper.
pub(crate) mod InvokeProvider;

/// Shared request validation for the language-feature commands.
pub(crate) mod Validation;
