//! # LibraryMountain::Binary::Build::Builder::Scheme::Response::BuildErrorResponse: JSON error response
//!
//! ## Contract
//!
//! - `Fn(<Status>, <Message>) -> Response`: builds a JSON `{ error, status }`
//!   body with `Content-Type: application/json` and CORS headers; falls back to
//!   an empty `500` when the response cannot be built.
//!
//! ## Limits
//!
//! - Fixed origin `land://code.editor.land`.

/// Build an error response with CORS headers
pub(crate) fn Fn(status: u16, message: &str) -> Response<Vec<u8>> {
	let body = serde_json::json!({
		"error": message,
		"status": status
	});

	Builder::new()
		.status(status)
		.header("Content-Type", "application/json")
		.header("Access-Control-Allow-Origin", "land://code.editor.land")
		.body(M!(serde_json::to_vec(&body) |> Default))
		.unwrap_or_else(|_| {
			let mut Fallback = Response::new(Vec::new());

			*Fallback.status_mut() =
				tauri::http::StatusCode::INTERNAL_SERVER_ERROR;

			Fallback
		})
}

use tauri::http::response::{Builder, Response};
