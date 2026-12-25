//! # LibraryMountain::RPC::Cocoon: the tonic Cocoon extension-host service
//!
//! ## Contract
//!
//! - Declares `CocoonService`: the generic protocol and handler modules are
//!   available on every route, while the tonic server trait implementation is
//!   gated inside the service on `RouteCocoon`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the service.

/// CocoonService: tonic gRPC server exposing the full extension-host API
/// surface. Non-Cocoon routes still compile the generic protocol handlers
/// (for example `asExternalUri` resolution and Sky output notifications).
pub mod CocoonService;
