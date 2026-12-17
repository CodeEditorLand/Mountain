//! # Mountain::IPC::WindServiceHandlers::NativeHost::OSStatistics
//!
//! ## What this is
//!
//! Wire method `nativeHost:getOSStatistics`: returns Electron-shaped
//! `{totalmem, freemem, loadavg}` (Unix triple; `[0,0,0]` elsewhere), cached
//! with a 10 s TTL; `OS_STATISTICS_CACHE`, `CACHE_TTL` and
//! `compute_os_statistics` live here because `Fn` alone reads them.
//!
//! ## What it refuses
//!
//! - A `System::new()` failure: zeroed figures with a well-formed array.

use std::{
	sync::{Mutex, OnceLock},
	time::{Duration, Instant},
};

use serde_json::{Value, json};

static OS_STATISTICS_CACHE:OnceLock<Mutex<Option<(Instant, Value)>>> =
	OnceLock::new();

const CACHE_TTL:Duration = Duration::from_secs(10);

pub async fn Fn() -> Result<Value, String> {
	let Cache = OS_STATISTICS_CACHE.get_or_init(|| Mutex::new(None));

	match Cache.lock() {
		Ok(Guard) => {
			match Guard.as_ref() {
				Some((ComputedAt, Cached)) => {
					if ComputedAt.elapsed() < CACHE_TTL {
						return Ok(Cached.clone());
					}
				},

				_ => {},
			}
		},

		Err(_) => {},
	}

	let Result = compute_os_statistics();

	match Cache.lock() {
		Ok(mut Guard) => {
			*Guard = Some((Instant::now(), Result.clone()));
		},

		Err(_) => {},
	}

	Ok(Result)
}

fn compute_os_statistics() -> Value {
	use sysinfo::System;

	let mut Sys = match System::new() {
		Ok(Sys) => Sys,

		Err(_) => {
			return json!({
				"totalmem": 0u64,
				"freemem": 0u64,
				"loadavg": [0.0, 0.0, 0.0]
			});
		},
	};

	Sys.refresh_memory();

	let TotalMem = Sys.total_memory();

	let FreeMem = Sys.available_memory();

	let LoadAvg = {
		#[cfg(unix)]
		{
			let Load = System::load_average().unwrap_or_default();

			vec![Load.one, Load.five, Load.fifteen]
		}

		#[cfg(not(unix))]
		{
			vec![0.0, 0.0, 0.0]
		}
	};

	json!({
		"totalmem": TotalMem,
		"freemem": FreeMem,
		"loadavg": LoadAvg
	})
}
