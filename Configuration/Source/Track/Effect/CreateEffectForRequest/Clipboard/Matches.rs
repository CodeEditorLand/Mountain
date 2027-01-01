//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Clipboard::Matches: clipboard method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the methods generated
//!   `EffectClaims::Claimed_Exact("Clipboard", MethodName)` accepts (`Clipboard.Read`,
//!   `Clipboard.Write` and the MainThread clipboard methods `readText` and
//!   `writeText`).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Clipboard.Read` or
/// `Clipboard.Write`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claimed_Exact("Clipboard", MethodName)
}
