//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::CacheTTL: statistics cache lifetime
//!

use std::time::Duration;

/// How long a cached statistics snapshot stays valid.
pub(super) const Const:Duration = Duration::from_secs(10);
