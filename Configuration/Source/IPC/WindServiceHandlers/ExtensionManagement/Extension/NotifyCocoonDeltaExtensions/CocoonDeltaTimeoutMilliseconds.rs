//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::CocoonDeltaTimeoutMilliseconds: delta RPC timeout
//!

/// Timeout for fire-and-forget `$deltaExtensions` notifications; long
/// enough to survive a busy Cocoon but short enough that install
/// feedback isn't blocked on a stalled extension host.
pub(super) const Const:u64 = 10_000;
