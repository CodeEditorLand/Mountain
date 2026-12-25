/// One monitoring tick: advance the uptime counters and emit
/// `mountain_performance_update`.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit` behind the environment gate, the tests pass a listener that
/// re-enters the state.
pub(in crate::IPC::WindAdvancedSync::Operations::Tasks::StartPerformanceMonitoring) fn Fn<
	F,
>(
	Stats:&Arc<Mutex<PerformanceStats>>,

	Emit:F,
) where
	F: Fn(&str, Value) -> bool, {
	let Payload:Option<Value> = {
		let Ok(mut StatsGuard) = Stats.lock() else {
			return;
		};

		StatsGuard.last_update = M!(SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			|> Default)
		.as_millis() as u64;

		StatsGuard.connection_uptime += 10;

		serde_json::to_value(&*StatsGuard).ok()
	};

	match Payload {
		Some(Payload) => {
			let _ = Emit("mountain_performance_update", Payload);
		},

		None => {},
	}
}

use std::{
	sync::{Arc, Mutex},
	time::SystemTime,
};

use serde_json::Value;

use crate::IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats;
