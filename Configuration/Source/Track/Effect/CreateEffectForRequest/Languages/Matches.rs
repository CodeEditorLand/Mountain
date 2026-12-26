//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Matches: language method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `Languages.GetAll`, the
//!   language-configuration / language-status methods
//!   `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus`,
//!   `removeLanguageStatus`, and the tokenization queries
//!   `computeFullSyntaxHighlighting` and `tokensAtPosition`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Languages.GetAll`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Languages").contains(&MethodName)
}
