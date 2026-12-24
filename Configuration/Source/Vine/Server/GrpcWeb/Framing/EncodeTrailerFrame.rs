//! # LibraryMountain::Vine::Server::GrpcWeb::Framing::EncodeTrailerFrame: trailer frame encoder
//!
//! ## Contract
//!
//! - `Fn(Headers, Fallback) -> Bytes`: encodes one gRPC-Web trailer frame from
//!   tonic trailers (or the initial trailers-only status when the body ends
//!   without trailers).
//!
//! ## Limits
//!
//! - Missing status defaults to `0`; message is sanitized before encoding.

use bytes::Bytes;
use http::HeaderMap;

use super::EncodeStatusTrailer;

use super::super::Headers::Sanitize;

/// Encode one gRPC-Web trailer frame from tonic trailers (or the initial
/// trailers-only status when the body ends without trailers).
pub(crate) fn Fn(
	Headers:&HeaderMap,

	Fallback:Option<(u16, String)>,
) -> Bytes {
	let Status = Headers
		.get("grpc-status")
		.and_then(|Value| Value.to_str().ok())
		.and_then(|Value| Value.trim().parse::<u16>().ok())
		.or_else(|| Fallback.as_ref().map(|(Status, _)| *Status))
		.unwrap_or(0);

	let Message = Headers
		.get("grpc-message")
		.and_then(|Value| Value.to_str().ok())
		.map(str::to_string)
		.or_else(|| Fallback.map(|(_, Message)| Message))
		.unwrap_or_default();

	EncodeStatusTrailer::Fn(Status, &Sanitize::Fn(Message))
}
