//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Lifecycle: construction and accessors
//!
//! ## Contract
//!
//! - Declares the lifecycle children: `ApplicationHandle`, `Create` and
//!   `RunTime`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constructor
//!   or accessor.

/// Host `AppHandle` accessor.
pub mod ApplicationHandle;

/// Builds the service and installs its reverse-RPC handler.
pub mod Create;

/// Shared runtime accessor.
pub mod RunTime;
