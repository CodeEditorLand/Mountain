//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::BuildNotModified: 304 response
//!
//! ## Contract
//!
//! - `Fn(<ETag>, <CacheControl>) -> Response`: `304 Not Modified` with `ETag`,
//!   `Cache-Control`, CORS and CORP headers and an empty body; falls back to
//!   `BuildErrorResponse::Fn(500, ...)` when the response cannot be built.
//!
//! ## Limits
//!
//! - Empty body only.

/// `304 Not Modified` carrying `ETag`, `Cache-Control`,
/// `Access-Control-Allow-Origin` and `Cross-Origin-Resource-Policy` with an
/// empty body.
pub(super) fn Fn(ETag: &str, CacheControl: &str) -> Response<Vec<u8>> {
	Builder::new()
		.status(304)
		.header("ETag", ETag)
		.header("Cache-Control", CacheControl)
		.header("Access-Control-Allow-Origin", "*")
		.header("Cross-Origin-Resource-Policy", "cross-origin")
		.body(Vec::new())
		.unwrap_or_else(|_| {
			BuildErrorResponse::Fn(500, "Failed to build response")
		})
}

use tauri::http::response::{Builder, Response};

use super::super::super::State::Response::BuildErrorResponse;
