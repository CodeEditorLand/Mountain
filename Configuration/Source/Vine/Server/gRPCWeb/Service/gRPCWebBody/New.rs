//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWebBody::New: wrap body
//!
//! ## Contract
//!
//! - `New(Inner, Initial) -> Self`: wraps `Inner` with an optional
//!   trailers-only status and no pending trailer frame.
//!
//! ## Limits
//!
//! - Stores the inputs only; no polling happens here.

impl ServicegRPCWebBody {
	pub(in super::super) fn New(
		Inner: TonicBody,

		Initial: Option<(u16, String)>,
	) -> Self {
		Self { Done: false, Initial, Inner, Trailer: None }
	}
}

use tonic::body::Body as TonicBody;

use super::ServicegRPCWebBody;
