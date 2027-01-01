//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWebBody: wrapped tonic body
//!
//! ## Contract
//!
//! - `Struct { Inner, Initial, Trailer, Done }`: wraps a tonic body so its
//!   trailers become a gRPC-Web trailer frame; `New(Inner, Initial)` seeds it.
//!
//! ## Limits
//!
//! - Emits at most one trailer frame and then ends the stream.

pub mod ImplHTTPBody;

pub mod New;

/// Wrap a tonic body so its trailers become a gRPC-Web trailer frame.
pub(super) struct ServicegRPCWebBody {
	pub(super) Inner: TonicBody,

	pub(super) Initial: Option<(u16, String)>,

	pub(super) Trailer: Option<Bytes>,

	pub(super) Done: bool,
}

use bytes::Bytes;
use tonic::body::Body as TonicBody;
