//! # CreateEffectForRequest::Diagnostics::Matches: diagnostics method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `Diagnostic.Set`, `Diagnostic.Clear` and the
//!   MainThread diagnostics methods `changeMany`, `clear` and
//!   `MainThreadDiagnosticsShape.clear` (the shape-qualified fallback Relay
//!   produces for the ambiguous `$clear` name).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Diagnostic.Set` or
/// `Diagnostic.Clear`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Diagnostics").contains(&MethodName)
}
