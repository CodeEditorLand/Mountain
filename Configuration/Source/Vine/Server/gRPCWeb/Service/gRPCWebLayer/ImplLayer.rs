//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWebLayer::ImplLayer: layer trait
//!
//! ## Contract
//!
//! - `Layer<S>::layer(Inner)`: wraps `Inner` in `gRPCWeb::Struct`.
//!
//! ## Limits
//!
//! - Constructs the wrapper only; no request adaptation happens here.

impl<S> Layer<S> for Struct {

	type Service = gRPCWeb::Struct<S>;

	fn layer(&self, Inner:S) -> Self::Service { gRPCWeb::Struct { Inner } }
}

use tower::Layer;

use super::{super::gRPCWeb, Struct};
