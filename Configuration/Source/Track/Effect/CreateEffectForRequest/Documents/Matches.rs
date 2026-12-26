//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::Matches: document method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `Document.Save`, `Document.SaveAs` and the
//!   MainThread document methods `trySaveDocument`, `tryOpenDocument` and
//!   `tryCreateDocument`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is `Document.Save` or `Document.SaveAs`.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Documents").contains(&MethodName)
}
