//! # LibraryMountain::Track::Effect::CreateEffectForRequest::TreeView::Matches: tree-view method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for the `$tree:` prefix and the `tree.`
//!   prefix.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns whether `MethodName` is a tree-view method.
pub fn Fn(MethodName: &str) -> bool {
	crate::EffectClaims::Matches("TreeView", MethodName)
}
