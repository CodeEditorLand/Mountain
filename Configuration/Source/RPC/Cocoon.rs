//! # LibraryMountain::RPC::Cocoon: the tonic Cocoon extension-host service
//!
//! ## Contract
//!
//! - Declares `CocoonService` (compiled with `RouteCocoon`; lean non-Cocoon
//!   route builds omit it).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the service.

/// CocoonService: tonic gRPC server exposing the full extension-host API
/// surface (compiled with `RouteCocoon`; lean non-Cocoon route builds omit it).
#[cfg(feature = "RouteCocoon")]
pub mod CocoonService;
