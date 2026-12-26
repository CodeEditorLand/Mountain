//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Git::Matches: git method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for `$gitExec`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `$gitExec`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Git").contains(&MethodName)
}
