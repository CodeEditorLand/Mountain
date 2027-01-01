//! # LibraryMountain::Vine::Server::MountainVinegRPCService::VineIPCProvider: Vine IPC bridge
//!
//! ## Contract
//!
//! - `MountainVinegRPCServiceVineIPCProvider`: thin IPC provider that bridges
//!   Vine notifications to the gRPC client by implementing the shared
//!   `Common::Workbench::IPC::Provider::IPCProviderTrait` (the only IPC
//!   provider trait; Vine's former local seam is deleted).
//!
//! ## Limits
//!
//! - Stateless marker struct; the trait impl owns the forwarding.

pub mod ImplIPCProvider;

/// Thin IPC provider that bridges Vine notifications to the gRPC client.
pub(super) struct MountainVinegRPCServiceVineIPCProvider;
