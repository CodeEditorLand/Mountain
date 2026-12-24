//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Operations: in-flight tracking
//!
//! ## Contract
//!
//! - Declares the operation tracking children: `RegisterOperation` and
//!   `UnregisterOperation`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation
//!   transition.

/// Registers an in-flight operation.
pub mod RegisterOperation;

/// Unregisters a completed operation.
pub mod UnregisterOperation;
