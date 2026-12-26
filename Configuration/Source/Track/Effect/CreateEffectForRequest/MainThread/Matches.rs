//! # CreateEffectForRequest::MainThread::Matches: MainThread method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for every method the generated `EffectClaims`
//!   table claims for `MainThread`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is claimed by the `MainThread` domain.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("MainThread").contains(&MethodName)
}
