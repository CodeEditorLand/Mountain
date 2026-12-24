//! # LibraryMountain::Command::LanguageFeature::Providers: language-feature provider implementations
//!
//! ## Contract
//!
//! - Declares the provider implementations: `CodeActions`, `Completions`,
//!   `Definition`, `Highlights`, `Hover` and `References`.
//! - Each owns one `Provide*Impl` function used by its `Commands` shell.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each provider
//!   implementation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Code-actions implementation for `MountainProvideCodeActions`.
pub mod CodeActions;

/// Completions implementation for `MountainProvideCompletions`.
pub mod Completions;

/// Go-to-definition implementation for `MountainProvideDefinition`.
pub mod Definition;

/// Document-highlights implementation for `MountainProvideDocumentHighlights`.
pub mod Highlights;

/// Hover implementation for `MountainProvideHover`.
pub mod Hover;

/// References implementation for `MountainProvideReferences`.
pub mod References;
