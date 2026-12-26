//! # LibraryMountain::Vine::Server::gRPCWeb::Headers::ApplyCors: CORS headers
//!
//! ## Contract
//!
//! - `Fn(Headers, Origin)`: adds CORS headers for one response. `Origin` is
//!   echoed when present; a missing origin gets `*`.
//!
//! ## Limits
//!
//! - Does not use cookies; the per-session `x-vine-auth-token` header is the
//!   credential.

/// Add CORS headers for one response. `Origin` is echoed when present; a
/// missing origin gets `*`.
pub(crate) fn Fn(Headers:&mut HeaderMap, Origin:Option<&HeaderValue>) {

	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_ORIGIN,

		Origin.cloned().unwrap_or_else(|| HeaderValue::from_static("*")),
	);

	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_METHODS,

		HeaderValue::from_static("POST, OPTIONS"),
	);

	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_HEADERS,

		HeaderValue::from_static(
			"content-type, x-grpc-web, x-user-agent, x-vine-auth-token, te, \
			 grpc-timeout, grpc-encoding, grpc-accept-encoding",
		),
	);

	Headers.insert(
		header::ACCESS_CONTROL_EXPOSE_HEADERS,

		HeaderValue::from_static(
			"grpc-status, grpc-message, grpc-status-details-bin",
		),
	);

	Headers.insert(
		header::ACCESS_CONTROL_MAX_AGE,

		HeaderValue::from_static("600"),
	);

	Headers.insert(header::VARY, HeaderValue::from_static("Origin"));
}

use http::{
	HeaderMap,
	header::{self, HeaderValue},
};
