//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::Syntax: color, highlight and symbol providers
//!
//! Router for the color, highlight, symbol, folding and linked-editing
//! providers; each child owns one operation.

/// ProvideDocumentColors.
#[path = "ProvideDocumentColors.rs"]
pub mod ProvideDocumentColors;

/// ProvideColorPresentations.
#[path = "ProvideColorPresentations.rs"]
pub mod ProvideColorPresentations;

/// ProvideDocumentHighlights.
#[path = "ProvideDocumentHighlights.rs"]
pub mod ProvideDocumentHighlights;

/// ProvideDocumentSymbols.
#[path = "ProvideDocumentSymbols.rs"]
pub mod ProvideDocumentSymbols;

/// ProvideFoldingRanges.
#[path = "ProvideFoldingRanges.rs"]
pub mod ProvideFoldingRanges;

/// ProvideLinkedEditingRanges.
#[path = "ProvideLinkedEditingRanges.rs"]
pub mod ProvideLinkedEditingRanges;
