//! # LibraryMountain::Vine::Server::GrpcWeb::Service::GrpcWeb: gRPC-Web service
//!
//! ## Contract
//!
//! - `Struct<S> { Inner }`: service produced by `GrpcWebLayer::Struct`;
//!   rewrites binary gRPC-Web requests to gRPC, adapts responses back and adds
//!   CORS headers.
//!
//! ## Limits
//!
//! - Binary gRPC-Web only; base64 (`application/grpc-web-text`) is refused with
//!   `415`.

pub mod ImplService;

/// Service produced by `GrpcWebLayer`.
#[derive(Clone)]
pub struct Struct<S> {
	pub(super) Inner:S,
}

use tonic::body::Body as TonicBody;
