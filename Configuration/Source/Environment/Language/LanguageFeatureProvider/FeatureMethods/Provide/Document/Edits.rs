//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::Edits: formatting, link and on-drop providers
//!
//! Router for the formatting, link, on-drop and multi-document providers; each
//! child owns one operation.

/// ProvideDocumentFormattingEdits.
#[path = "ProvideDocumentFormattingEdits.rs"]
pub mod ProvideDocumentFormattingEdits;

/// ProvideDocumentRangeFormattingEdits.
#[path = "ProvideDocumentRangeFormattingEdits.rs"]
pub mod ProvideDocumentRangeFormattingEdits;

/// ProvideDocumentRangesFormattingEdits.
#[path = "ProvideDocumentRangesFormattingEdits.rs"]
pub mod ProvideDocumentRangesFormattingEdits;

/// ProvideDocumentLinks.
#[path = "ProvideDocumentLinks.rs"]
pub mod ProvideDocumentLinks;

/// ProvideDocumentOnDropEdits.
#[path = "ProvideDocumentOnDropEdits.rs"]
pub mod ProvideDocumentOnDropEdits;

/// ProvideMultiDocumentHighlights.
#[path = "ProvideMultiDocumentHighlights.rs"]
pub mod ProvideMultiDocumentHighlights;
