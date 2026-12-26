//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::Matches: status-bar method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the `$statusBar:` prefix,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a status-bar method.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Matches("StatusBar", MethodName)
}
