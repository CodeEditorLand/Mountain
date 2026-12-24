//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::NewID::Sequence: monotonic id counter
//!

use std::sync::atomic::AtomicU64;

/// The next numeric suffix; starts at `1`.
pub(super) static Const:AtomicU64 = AtomicU64::new(1);
