//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::Tokens: token and selection providers
//!
//! Router for the evaluatable-expression, inline-values, semantic-token and
//! selection-range providers; each child owns one operation.

/// ProvideEvaluatableExpression.
#[path = "ProvideEvaluatableExpression.rs"]
pub mod ProvideEvaluatableExpression;

/// ProvideInlineValues.
#[path = "ProvideInlineValues.rs"]
pub mod ProvideInlineValues;

/// ProvideSemanticTokensFull.
#[path = "ProvideSemanticTokensFull.rs"]
pub mod ProvideSemanticTokensFull;

/// ProvideDocumentRangeSemanticTokens.
#[path = "ProvideDocumentRangeSemanticTokens.rs"]
pub mod ProvideDocumentRangeSemanticTokens;

/// ProvideSelectionRanges.
#[path = "ProvideSelectionRanges.rs"]
pub mod ProvideSelectionRanges;
