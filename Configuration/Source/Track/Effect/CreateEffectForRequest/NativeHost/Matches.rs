//! # LibraryMountain::Track::Effect::CreateEffectForRequest::NativeHost::Matches: native-host method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true only for `NativeHost.OpenExternal`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `NativeHost.OpenExternal`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("NativeHost").contains(&MethodName)
}
