//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWebLayer::ImplLayer: layer trait
//!
//! ## Contract
//!
//! - `Layer<S>::layer(Inner)`: wraps `Inner` in `gRPCWeb::ServicegRPCWeb`.
//!
//! ## Limits
//!
//! - Constructs the wrapper only; no request adaptation happens here.

impl<S> Layer<S> for ServicegRPCWebLayer {
	type Service = gRPCWeb::ServicegRPCWeb<S>;

	fn layer(&self, Inner: S) -> Self::Service {
		gRPCWeb::ServicegRPCWeb { Inner }
	}
}

use tower::Layer;

use super::{super::gRPCWeb, ServicegRPCWebLayer};
