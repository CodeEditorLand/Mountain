//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWeb: gRPC-Web service
//!
//! ## Contract
//!
//! - `Struct<S> { Inner }`: service produced by
//!   `gRPCWebLayer::ServicegRPCWebLayer`; rewrites binary gRPC-Web requests to
//!   gRPC, adapts responses back and adds CORS headers.
//!
//! ## Limits
//!
//! - Binary gRPC-Web only; base64 (`application/grpc-web-text`) is refused with
//!   `415`.

pub mod ImplService;

/// Service produced by `gRPCWebLayer`.
#[derive(Clone)]
pub struct ServicegRPCWeb<S> {
	pub(super) Inner: S,
}

use tonic::body::Body as TonicBody;
