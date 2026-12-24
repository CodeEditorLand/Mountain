//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWatch::WatchHandleSequence: watcher handle counter
//!

use std::sync::atomic::AtomicU64;

/// Monotonic watcher handle counter; starts at 1.
pub(super) static Const:AtomicU64 = AtomicU64::new(1);
