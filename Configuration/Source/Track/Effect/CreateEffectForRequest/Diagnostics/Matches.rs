//! # CreateEffectForRequest::Diagnostics::Matches: diagnostics method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: reads the generated `EffectClaims` table for the
//!   diagnostics domain.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Diagnostic.Set` or
/// `Diagnostic.Clear`.
pub fn Fn(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Diagnostics").contains(&MethodName)
}
