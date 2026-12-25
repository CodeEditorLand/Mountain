//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code: code providers
//!
//! ## Contract
//!
//! - Declares the `Code` language-feature provider operations:
//!   `ProvideCodeActions`, `ProvideCodeLenses`, `ProvideFileDecoration`,
//!   `ProvideNewSymbolNames`, `ProvideOnTypeFormattingEdits`,
//!   `ProvidePasteEdits`, `ProvideStructuralDiff`, `ProvideWorkSpaceSymbols`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// ProvideCodeActions.
#[path = "Code/ProvideCodeActions.rs"]
pub mod ProvideCodeActions;

/// ProvideCodeLenses.
#[path = "Code/ProvideCodeLenses.rs"]
pub mod ProvideCodeLenses;

/// ProvideFileDecoration.
#[path = "Code/ProvideFileDecoration.rs"]
pub mod ProvideFileDecoration;

/// ProvideNewSymbolNames.
#[path = "Code/ProvideNewSymbolNames.rs"]
pub mod ProvideNewSymbolNames;

/// ProvideOnTypeFormattingEdits.
#[path = "Code/ProvideOnTypeFormattingEdits.rs"]
pub mod ProvideOnTypeFormattingEdits;

/// ProvidePasteEdits.
#[path = "Code/ProvidePasteEdits.rs"]
pub mod ProvidePasteEdits;

/// ProvideStructuralDiff.
#[path = "Code/ProvideStructuralDiff.rs"]
pub mod ProvideStructuralDiff;

/// ProvideWorkSpaceSymbols.
#[path = "Code/ProvideWorkSpaceSymbols.rs"]
pub mod ProvideWorkSpaceSymbols;
