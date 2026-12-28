//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Matches: webview method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for every method the generated
//!   `EffectClaims` table claims for `Webview` (the list is in the parent
//!   `Webview` contract).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a webview method.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Matches("Webview", MethodName)
}
