//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl: trait implementations
//!
//! ## Contract
//!
//! - Declares the trait impls: `ImplApplicationStateAccess`,
//!   `ImplMountainService` and `ImplVineHost`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one trait impl.

/// Implements `Vine::Host::ApplicationStateAccess::HostApplicationStateAccess`.
pub mod ImplApplicationStateAccess;

/// Implements the generated `MountainService` gRPC trait.
pub mod ImplMountainService;

/// Implements `Vine::Host::VineHost::HostVineHost`.
pub mod ImplVineHost;
