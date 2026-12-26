//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Secrets::Matches: secret method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for `secrets.get`, `secrets.store`,
//!   `secrets.delete` and the MainThread secret-state methods `getPassword`,
//!   `setPassword`, `deletePassword` and `getKeys`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is one of the secret-storage methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Secrets").contains(&MethodName)
}
