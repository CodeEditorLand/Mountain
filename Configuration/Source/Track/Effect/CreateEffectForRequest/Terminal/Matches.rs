//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Matches: terminal method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the `$terminal:` prefix, the
//!   `Terminal.` prefix and the bare MainThread camelCase methods claimed as
//!   exact rows (`registerProfileProvider`, `sendProcessData`,
//!   `setEnvironmentVariableCollection`, `startLinkProvider`, ...).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a terminal method.
pub fn Fn(MethodName: &str) -> bool {
	crate::EffectClaims::Matches("Terminal", MethodName)
}
