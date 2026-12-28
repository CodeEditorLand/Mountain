//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Matches: authentication method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the `Authentication.*` methods the generated
//!   `EffectClaims` table claims for the `Authentication` domain.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the three authentication
/// methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Authentication").contains(&MethodName)
}
