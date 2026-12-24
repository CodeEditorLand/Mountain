//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterCreate::NextHostID: monotonic host id counter
//!

use std::sync::atomic::AtomicU64;

/// Monotonic next extension-host id.
pub(super) static Const:AtomicU64 = AtomicU64::new(1);
