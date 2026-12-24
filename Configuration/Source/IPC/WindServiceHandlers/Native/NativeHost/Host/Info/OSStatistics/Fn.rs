//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::Fn::Fn: returns memory and load averages
//!

use std::time::Instant;
use std::sync::Mutex;

use serde_json::Value;

use super::{
	CacheTTL::Const as CacheTTL,
	ComputeOSStatistics::Fn as ComputeOSStatistics,
	OSStatisticsCache::Const as OSStatisticsCache,
};

/// Returns cached OS statistics, recomputing after `CacheTTL` elapses.
///
/// Always returns `Ok`; a poisoned mutex is ignored.
pub async fn Fn() -> Result<Value, String> {
	let Cache = OSStatisticsCache.get_or_init(|| Mutex::new(None));

	match Cache.lock() {
		Ok(Guard) => {
			match Guard.as_ref() {
				Some((ComputedAt, Cached)) => {
					if ComputedAt.elapsed() < CacheTTL {
						return Ok(Cached.clone());
					}
				},

				_ => {},
			}
		},

		Err(_) => {},
	}

	let Result = ComputeOSStatistics();

	match Cache.lock() {
		Ok(mut Guard) => {
			*Guard = Some((Instant::now(), Result.clone()));
		},

		Err(_) => {},
	}

	Ok(Result)
}
