//! # LibraryMountain::Vine::Server::MountainVinegRPCService::VineIPCProvider: Vine IPC bridge
//!
//! ## Contract
//!
//! - `Struct`: thin IPC provider that bridges Vine notifications to the gRPC
//!   client via `Vine::Host::IPCProvider::Trait`.
//!
//! ## Limits
//!
//! - Stateless marker struct; the trait impl owns the forwarding.

pub mod ImplIPCProvider;

/// Thin IPC provider that bridges Vine notifications to the gRPC client.
pub(super) struct MountainVinegRPCServiceVineIPCProvider;
