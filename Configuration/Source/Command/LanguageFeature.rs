//! # LibraryMountain::Command::LanguageFeature: Tauri language-feature commands
//!
//! ## Contract
//!
//! - Declares the language-feature children grouped by category: `Commands`
//!   (the six wire-bound commands `MountainProvideCodeActions`,
//!   `MountainProvideCompletions`, `MountainProvideDefinition`,
//!   `MountainProvideDocumentHighlights`, `MountainProvideHover` and
//!   `MountainProvideReferences`), `Providers` (the `Provide*Impl` functions in
//!   `CodeActions`, `Completions`, `Definition`, `Highlights`, `Hover` and
//!   `References`) and `Support` (`InvokeProvider` and `Validation`).
//! - Each public command is a thin shell delegating to a `pub(in
//!   crate::Command::LanguageFeature)` `Provide*Impl` function in its provider
//!   module.
//! - `Support::InvokeProvider::InvokeProvider` resolves the provider and
//!   serialises the result;
//!   `Support::Validation::ValidateLanguageFeatureRequest` checks a non-empty
//!   URI and integer `line`/`character`.
//! - Errors propagate as `Result<Value, String>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.
//! - The helper modules are `pub(crate)` but their functions are `pub(in
//!   crate::Command::LanguageFeature)`, so they are only callable inside
//!   `Command::LanguageFeature`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Wire-bound `MountainProvide*` command shells.
pub mod Commands;

/// Language-feature provider implementations.
pub mod Providers;

/// Shared provider invocation and request validation helpers.
pub mod Support;
