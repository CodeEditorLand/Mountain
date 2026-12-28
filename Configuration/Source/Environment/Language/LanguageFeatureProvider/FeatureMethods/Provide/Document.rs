//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document: document providers
//!
//! ## Contract
//!
//! - Declares the `Document` language-feature provider operations under the
//!   `Syntax` and `Edits` categories: `ProvideDocumentColors`,
//!   `ProvideColorPresentations`, `ProvideDocumentFormattingEdits`,
//!   `ProvideDocumentHighlights`, `ProvideDocumentLinks`,
//!   `ProvideDocumentOnDropEdits`, `ProvideDocumentRangeFormattingEdits`,
//!   `ProvideDocumentRangesFormattingEdits`, `ProvideDocumentSymbols`,
//!   `ProvideFoldingRanges`, `ProvideLinkedEditingRanges`,
//!   `ProvideMultiDocumentHighlights`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! ## Categories
//!
//! - `Syntax` groups the color, highlight, symbol, folding and linked-editing
//!   providers: `ProvideDocumentColors`, `ProvideColorPresentations`,
//!   `ProvideDocumentHighlights`, `ProvideDocumentSymbols`,
//!   `ProvideFoldingRanges` and `ProvideLinkedEditingRanges`.
//! - `Edits` groups the formatting, link, on-drop and multi-document providers:
//!   `ProvideDocumentFormattingEdits`, `ProvideDocumentRangeFormattingEdits`,
//!   `ProvideDocumentRangesFormattingEdits`, `ProvideDocumentLinks`,
//!   `ProvideDocumentOnDropEdits` and `ProvideMultiDocumentHighlights`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Document::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Document/Syntax.rs"]
pub mod Syntax;

#[path = "Document/Edits.rs"]
pub mod Edits;

pub use Syntax::*;

pub use Edits::*;
