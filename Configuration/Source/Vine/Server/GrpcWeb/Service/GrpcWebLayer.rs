//! # LibraryMountain::Vine::Server::GrpcWeb::Service::GrpcWebLayer: tower layer
//!
//! ## Contract
//!
//! - `Struct`: tower layer that adapts gRPC-Web/HTTP1 requests to the tonic
//!   router and adds CORS headers; `Layer::layer` produces
//!   `GrpcWeb::Struct<S>`.
//!
//! ## Limits
//!
//! - Zero-sized marker layer; all adaptation lives in `GrpcWeb::Struct`.

pub mod ImplLayer;

/// Tower layer that adapts gRPC-Web/HTTP1 requests to the tonic router and
/// adds CORS headers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Struct;
