//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::Matches: workspace method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for every workspace method claimed by
//!   `EffectClaims::Claims("Workspace")`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a workspace method.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Workspace").contains(&MethodName)
}
