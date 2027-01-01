//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::IfNoneMatchSatisfied: conditional request predicate
//!
//! ## Contract
//!
//! - `Fn(<Request>, <ETag>) -> bool`: true when the request's `If-None-Match`
//!   header carries the exact tag or `*`.
//!
//! ## Limits
//!
//! - Exact tag comparison; no weak-tag normalization.

/// True when the request carries an `If-None-Match` header that
/// matches `ETag` (exact tag match or `*`).
pub(super) fn Fn(
	Request: &tauri::http::request::Request<Vec<u8>>,

	ETag: &str,
) -> bool {
	Request
		.headers()
		.get("if-none-match")
		.and_then(|Value| Value.to_str().ok())
		.map(|Header| {
			Header.split(',').any(|Candidate| {
				let Trimmed = Candidate.trim();

				Trimmed == "*" || Trimmed == ETag
			})
		})
		.unwrap_or(false)
}
