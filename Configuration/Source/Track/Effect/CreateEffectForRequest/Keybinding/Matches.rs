//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Keybinding::Matches: keybinding method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for `Keybinding.GetResolved`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Keybinding.GetResolved`.
pub fn Fn(MethodName: &str) -> bool {
	crate::EffectClaims::Claimed_Exact("Keybinding", MethodName)
}
