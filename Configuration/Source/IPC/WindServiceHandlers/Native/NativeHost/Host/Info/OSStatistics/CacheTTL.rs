//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::CacheTTL: statistics cache lifetime
//!

/// How long a cached statistics snapshot stays valid.
pub(super) const Const:Duration = Duration::from_secs(10);

use std::time::Duration;
