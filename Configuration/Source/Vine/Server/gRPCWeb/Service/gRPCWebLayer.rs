//! # LibraryMountain::Vine::Server::gRPCWeb::Service::gRPCWebLayer: tower layer
//!
//! ## Contract
//!
//! - `ServicegRPCWebLayer`: tower layer that adapts gRPC-Web/HTTP1 requests to
//!   the tonic router and adds CORS headers; `Layer::layer` produces
//!   `gRPCWeb::ServicegRPCWeb<S>`.
//!
//! ## Limits
//!
//! - Zero-sized marker layer; all adaptation lives in
//!   `gRPCWeb::ServicegRPCWeb`.

pub mod ImplLayer;

/// Tower layer that adapts gRPC-Web/HTTP1 requests to the tonic router and
/// adds CORS headers.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServicegRPCWebLayer;
