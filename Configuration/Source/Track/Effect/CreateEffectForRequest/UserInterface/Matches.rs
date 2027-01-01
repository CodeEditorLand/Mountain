//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Matches: user-interface method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the `UserInterface.` prefix and the
//!   extension-facing message, quick-pick, input-box, dialog and progress
//!   method names.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a user-interface method.
pub fn Fn(MethodName: &str) -> bool {
	crate::EffectClaims::Matches("UserInterface", MethodName)
}
