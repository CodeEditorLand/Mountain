//! # LibraryMountain::Vine::Server::GrpcWeb::Service::GrpcWebLayer::ImplLayer: layer trait
//!
//! ## Contract
//!
//! - `Layer<S>::layer(Inner)`: wraps `Inner` in `GrpcWeb::Struct`.
//!
//! ## Limits
//!
//! - Constructs the wrapper only; no request adaptation happens here.

use tower::Layer;

use super::Struct;

use super::super::GrpcWeb;

impl<S> Layer<S> for Struct {
	type Service = GrpcWeb::Struct<S>;

	fn layer(&self, Inner:S) -> Self::Service { GrpcWeb::Struct { Inner } }
}
