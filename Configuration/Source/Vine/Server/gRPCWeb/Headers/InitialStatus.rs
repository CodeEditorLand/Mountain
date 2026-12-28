//! # LibraryMountain::Vine::Server::gRPCWeb::Headers::InitialStatus: trailers-only status
//!
//! ## Contract
//!
//! - `Fn(Headers) -> Option<(u16, String)>`: reads a trailers-only status from
//!   the inner response headers and sanitizes its message.
//!
//! ## Limits
//!
//! - Returns `None` when `grpc-status` is absent or not a `u16`.

/// Read a trailers-only status from the inner response headers.
pub(crate) fn Fn(Headers:&HeaderMap) -> Option<(u16, String)> {

	let Status = Headers
		.get("grpc-status")
		.and_then(|Value| Value.to_str().ok())
		.and_then(|Value| Value.trim().parse::<u16>().ok())?;

	Some((
		Status,

		Sanitize::Fn(
			Headers
				.get("grpc-message")
				.and_then(|Value| Value.to_str().ok())
				.unwrap_or("")
				.to_string(),
		),
	))
}

use http::HeaderMap;

use super::Sanitize;
