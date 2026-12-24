//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Grove::Matches: Grove method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for every `grove:*` method.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a `grove:*` service registry method.
pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Matches("Grove", MethodName)
}
