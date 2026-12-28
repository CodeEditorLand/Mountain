//! # LibraryMountain::Track::Effect::CreateEffectForRequest::FileSystem::Matches: filesystem method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `FileSystem.ReadFile`, `WriteFile`,
//!   `ReadDirectory`, `Stat`, `CreateDirectory`, `Delete`, `Rename`, `Copy`,
//!   the aliases `openDocument`, `readFile` and `stat`, and the MainThread
//!   `ensureActivation` and `onFileSystemChange` methods.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is a `FileSystem.*` method or one of the
/// folded aliases `openDocument`, `readFile` and `stat`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("FileSystem").contains(&MethodName)
}
