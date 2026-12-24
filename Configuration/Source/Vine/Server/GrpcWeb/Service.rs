//! # LibraryMountain::Vine::Server::GrpcWeb::Service: gRPC-Web service layer
//!
//! ## Contract
//!
//! - Declares the service children: `GrpcWeb`, `GrpcWebBody` and
//!   `GrpcWebLayer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one service
//!   wrapper.

/// gRPC-Web service rewriting requests and responses.
pub mod GrpcWeb;

/// Wrapped tonic body that appends the trailer frame.
pub mod GrpcWebBody;

/// Tower layer that adapts gRPC-Web/HTTP1 requests.
pub mod GrpcWebLayer;
