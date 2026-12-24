//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::OSStatistics::ComputeOSStatistics: compute statistics
//!

/// Computes total/free memory and load averages from `sysinfo`.
pub(super) fn Fn() -> Value {
	let mut Sys = M!(Take_Ok_Or(System::new(), Sys, _, {
		return json!({
			"totalmem": 0u64,
			"freemem": 0u64,
			"loadavg": [0.0, 0.0, 0.0]
		});
	}));

	Sys.refresh_memory();

	let TotalMem = Sys.total_memory();

	use sysinfo::System;

	json!({
		"freemem": Sys.available_memory(),
		"loadavg": ({
		#[cfg(unix)]
		{
			let Load = M!(System::load_average() |> Default);

			vec![Load.one, Load.five, Load.fifteen]
		}

		#[cfg(not(unix))]
		{
			vec![0.0, 0.0, 0.0]
		}
	}),
		"totalmem": TotalMem
	})
}

use serde_json::{Value, json};
