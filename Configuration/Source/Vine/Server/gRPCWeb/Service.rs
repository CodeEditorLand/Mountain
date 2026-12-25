//! # LibraryMountain::Vine::Server::gRPCWeb::Service: gRPC-Web service layer
//!
//! ## Contract
//!
//! - Declares the service children: `gRPCWeb`, `gRPCWebBody` and
//!   `gRPCWebLayer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one service
//!   wrapper.

/// gRPC-Web service rewriting requests and responses.
pub mod gRPCWeb;

/// Wrapped tonic body that appends the trailer frame.
pub mod gRPCWebBody;

/// Tower layer that adapts gRPC-Web/HTTP1 requests.
pub mod gRPCWebLayer;
