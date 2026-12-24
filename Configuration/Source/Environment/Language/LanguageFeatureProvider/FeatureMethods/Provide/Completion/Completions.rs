//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::Completions: completion and hover providers
//!
//! Router for the completion, inline-completion, signature-help, hover and
//! inlay-hint providers; each child owns one operation.

/// ProvideCompletions.
#[path = "ProvideCompletions.rs"]
pub mod ProvideCompletions;

/// ProvideInlineCompletionItems.
#[path = "ProvideInlineCompletionItems.rs"]
pub mod ProvideInlineCompletionItems;

/// ProvideSignatureHelp.
#[path = "ProvideSignatureHelp.rs"]
pub mod ProvideSignatureHelp;

/// ProvideHover.
#[path = "ProvideHover.rs"]
pub mod ProvideHover;

/// ProvideInlayHints.
#[path = "ProvideInlayHints.rs"]
pub mod ProvideInlayHints;
