//! # Mountain::Command::LanguageFeature: Tauri language-feature commands
//!
//! ## What this is
//!
//! Bridges Monaco language requests from Sky into the
//! `LanguageFeatureProvider` registry via six wire-bound commands
//! (`MountainProvideHover`, `MountainProvideCodeActions`,
//! `MountainProvideDocumentHighlights`, `MountainProvideCompletions`,
//! `MountainProvideDefinition`, `MountainProvideReferences`), each a thin shell
//! delegating to `pub(crate)` `provide_*_impl` siblings; errors propagate as
//! `Result<Value, String>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   command.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Mountainprovidecodeactions module.
pub mod MountainProvideCodeActions;

/// Mountainprovidecompletions module.
pub mod MountainProvideCompletions;

/// Mountainprovidedefinition module.
pub mod MountainProvideDefinition;

/// Mountainprovidedocumenthighlights module.
pub mod MountainProvideDocumentHighlights;

/// Mountainprovidehover module.
pub mod MountainProvideHover;

/// Mountainprovidereferences module.
pub mod MountainProvideReferences;

pub(crate) mod CodeActions;

pub(crate) mod Completions;

pub(crate) mod Definition;

pub(crate) mod Highlights;

pub(crate) mod Hover;

pub(crate) mod References;

pub(crate) mod InvokeProvider;

pub(crate) mod Validation;
