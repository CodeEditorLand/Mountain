//! # Mountain::IPC::WindServiceHandlers::NativeHost::OSStatistics: returns memory and load averages
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns Electron-shaped `{freemem,
//!   loadavg, totalmem}` from `sysinfo::System`, cached for `CacheTTL` (10 s)
//!   in `OSStatisticsCache`; `loadavg` is the Unix triple and `[0, 0, 0]`
//!   elsewhere.
//! - `MUST` answer zeroed figures with a well-formed `loadavg` array when
//!   `System::new()` fails (mechanism: early `return json!(...)` in
//!   `ComputeOSStatistics`).
//! - `MUST` answer `Ok` always; a poisoned cache mutex is ignored (mechanism:
//!   empty `Err(_)` match arms).
//!
//! ## Limits
//!
//! - Does not refresh a cached snapshot within `CacheTTL`.
//! - A lock failure skips the cache read/write and recomputes uncached.
//!
//! Implementation detail: `OSStatisticsCache`, `CacheTTL` and
//! `ComputeOSStatistics` are read only by `Fn`.

use std::{
	sync::{Mutex, OnceLock},
	time::{Duration, Instant},
};

use serde_json::{Value, json};

/// Cached `(computed at, value)` pair guarded by a mutex.
static OSStatisticsCache:OnceLock<Mutex<Option<(Instant, Value)>>> =
	OnceLock::new();

/// How long a cached statistics snapshot stays valid.
const CacheTTL:Duration = Duration::from_secs(10);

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

/// Computes total/free memory and load averages from `sysinfo`.
fn ComputeOSStatistics() -> Value {
	use sysinfo::System;

	let mut Sys = M!(Take_Ok_Or(System::new(), Sys, _, {
		return json!({
			"totalmem": 0u64,
			"freemem": 0u64,
			"loadavg": [0.0, 0.0, 0.0]
		});
	}));

	Sys.refresh_memory();

	let TotalMem = Sys.total_memory();

	let FreeMem = Sys.available_memory();

	let LoadAvg = {
		#[cfg(unix)]
		{
			let Load = M!(System::load_average() |> Default);

			vec![Load.one, Load.five, Load.fifteen]
		}

		#[cfg(not(unix))]
		{
			vec![0.0, 0.0, 0.0]
		}
	};

	json!({
		"freemem": FreeMem,
		"loadavg": LoadAvg,
		"totalmem": TotalMem
	})
}
