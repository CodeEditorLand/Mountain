//! # CreateEffectForRequest::Diagnostics::Matches: diagnostics method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: reads the generated `EffectClaims` table for the
//!   diagnostics domain: `Diagnostic.Set`, `Diagnostic.Clear` and the
//!   MainThread diagnostics wires `changeMany`, `clear` and
//!   `MainThreadDiagnosticsShape.clear` (the shape-qualified fallback Relay
//!   produces for the ambiguous `$clear` name).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the diagnostics effect wires.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Diagnostics").contains(&MethodName)
}
