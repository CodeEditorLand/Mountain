//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Storage::Matches: storage method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for `Storage.Get`, `Storage.Set`,
//!   `Storage.GetItems` and the MainThread storage methods
//!   `initializeExtensionStorage`, `setValue` and
//!   `registerExtensionStorageKeysToSync`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is one of the extension-storage methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Storage").contains(&MethodName)
}
