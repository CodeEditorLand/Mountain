//! # LibraryMountain::RPC::Cocoon::CocoonService::NextChannelID: outbound channel slot counter

/// Monotonic counter for outbound channel slots in `CHANNEL_REGISTRY::Const`.
/// Shared with
/// `Vine::Server::MountainVinegRPCService::MountainVinegRPCService::MountainVinegRPCServiceMountainVinegRPCService::open_channel_from_cocoon`
/// so channel ids stay unique across both stream directions.
pub(crate) static Const: AtomicU64 = AtomicU64::new(1);

use std::sync::atomic::AtomicU64;
