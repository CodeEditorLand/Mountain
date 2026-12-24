//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::OSStatisticsCache: cached statistics snapshot
//!

/// Cached `(computed at, value)` pair guarded by a mutex.
pub(super) static Const:OnceLock<Mutex<Option<(Instant, Value)>>> =
	OnceLock::new();

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use serde_json::Value;
