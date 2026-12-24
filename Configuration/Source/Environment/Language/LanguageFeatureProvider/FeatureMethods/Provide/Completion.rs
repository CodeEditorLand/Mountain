//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion: completion providers
//!
//! ## Contract
//!
//! - Declares the `Completion` language-feature provider operations under the
//!   `Completions` and `Tokens` categories: `ProvideCompletions`,
//!   `ProvideInlineCompletionItems`, `ProvideSignatureHelp`, `ProvideHover`,
//!   `ProvideEvaluatableExpression`, `ProvideInlineValues`, `ProvideInlayHints`,
//!   `ProvideSemanticTokensFull`, `ProvideDocumentRangeSemanticTokens`,
//!   `ProvideSelectionRanges`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! ## Categories
//!
//! - `Completions` groups the completion, inline-completion, signature-help,
//!   hover and inlay-hint providers: `ProvideCompletions`,
//!   `ProvideInlineCompletionItems`, `ProvideSignatureHelp`, `ProvideHover` and
//!   `ProvideInlayHints`.
//! - `Tokens` groups the evaluatable-expression, inline-values, semantic-token
//!   and selection-range providers: `ProvideEvaluatableExpression`,
//!   `ProvideInlineValues`, `ProvideSemanticTokensFull`,
//!   `ProvideDocumentRangeSemanticTokens` and `ProvideSelectionRanges`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Completion::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Completion/Completions.rs"]
pub mod Completions;

#[path = "Completion/Tokens.rs"]
pub mod Tokens;

pub use Completions::*;

pub use Tokens::*;
