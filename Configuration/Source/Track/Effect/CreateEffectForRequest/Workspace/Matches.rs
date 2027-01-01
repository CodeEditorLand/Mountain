//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::Matches: workspace method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for every workspace method claimed by
//!   `EffectClaims::Claimed_Exact("Workspace", MethodName)`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a workspace method.
pub fn Fn(MethodName: &str) -> bool {
	crate::EffectClaims::Claimed_Exact("Workspace", MethodName)
}
