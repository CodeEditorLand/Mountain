//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::State::NextFD: monotonic fd counter
//!

/// Monotonic counter for descriptor numbers; starts at 1.
pub(in crate::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd) static Static:AtomicU32 = AtomicU32::new(1);

use std::sync::atomic::AtomicU32;
