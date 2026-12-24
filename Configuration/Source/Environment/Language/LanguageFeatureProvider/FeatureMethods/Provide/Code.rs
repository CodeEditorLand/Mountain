//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code: code providers
//!
//! ## Contract
//!
//! - Declares the `Code` language-feature provider operations: `ProvideCodeActions`, `ProvideCodeLenses`, `ProvideFileDecoration`, `ProvideNewSymbolNames`, `ProvideOnTypeFormattingEdits`, `ProvidePasteEdits`, `ProvideStructuralDiff`, `ProvideWorkSpaceSymbols`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! Schema index: this file declares its children and holds no definition of its own.

/// ProvideCodeActions.
pub mod ProvideCodeActions;

/// ProvideCodeLenses.
pub mod ProvideCodeLenses;

/// ProvideFileDecoration.
pub mod ProvideFileDecoration;

/// ProvideNewSymbolNames.
pub mod ProvideNewSymbolNames;

/// ProvideOnTypeFormattingEdits.
pub mod ProvideOnTypeFormattingEdits;

/// ProvidePasteEdits.
pub mod ProvidePasteEdits;

/// ProvideStructuralDiff.
pub mod ProvideStructuralDiff;

/// ProvideWorkSpaceSymbols.
pub mod ProvideWorkSpaceSymbols;
