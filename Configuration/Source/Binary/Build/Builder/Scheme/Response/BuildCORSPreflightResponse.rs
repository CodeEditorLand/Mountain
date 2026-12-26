//! # LibraryMountain::Binary::Build::Builder::Scheme::Response::BuildCORSPreflightResponse: CORS preflight
//!
//! ## Contract
//!
//! - `Fn() -> Response`: `204` preflight allowing `land://code.editor.land`
//!   with `GET, POST, PUT, DELETE, PATCH, OPTIONS`, the JSON/auth headers and
//!   an `86400` max age; falls back to an empty `204` when the response cannot
//!   be built.
//!
//! ## Limits
//!
//! - Fixed origin and header list.

/// Build a CORS preflight response
pub(crate) fn Fn() -> Response<Vec<u8>> {

	Builder::new()
		.status(204)
		.header("Access-Control-Allow-Origin", "land://code.editor.land")
		.header(
			"Access-Control-Allow-Methods",

			"GET, POST, PUT, DELETE, PATCH, OPTIONS",
		)
		.header(
			"Access-Control-Allow-Headers",

			"Content-Type, Authorization, X-Requested-With",
		)
		.header("Access-Control-Max-Age", "86400")
		.body(Vec::new())
		.unwrap_or_else(|_| {
			let mut Fallback = Response::new(Vec::new());

			*Fallback.status_mut() = tauri::http::StatusCode::NO_CONTENT;

			Fallback
		})
}

use tauri::http::response::{Builder, Response};
