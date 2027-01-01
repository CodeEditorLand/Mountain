//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::OSStatisticsCache: cached statistics snapshot

/// Cached `(computed at millis, value)` pair guarded by a mutex.
pub(super) static Const: OnceLock<Mutex<Option<(u64, Value)>>> =
	OnceLock::new();

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
