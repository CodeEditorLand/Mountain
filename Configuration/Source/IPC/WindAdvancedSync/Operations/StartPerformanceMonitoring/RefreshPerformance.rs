/// One monitoring tick: advance the uptime counters and emit
/// `mountain_performance_update`.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit` behind the environment gate, the tests pass a listener that
/// re-enters the state.
#[cfg(not(feature = "ReactorWindSync"))]
pub(in crate::IPC::WindAdvancedSync::Operations::Tasks::StartPerformanceMonitoring) fn Fn<
	F,

>(
	Stats:&Arc<Mutex<PerformanceStats>>,

	Emit:F,
) where
	F: Fn(&str, Value) -> bool, {

	match {
		let Eliminated:Option<Value> = {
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

		Eliminated
	} {
		Some(Payload) => {
			let _ = Emit("mountain_performance_update", Payload);
		},

		None => {},
	}
}

/// Reactor mode: awaits the typed `Tick` reply from the performance-stats
/// reactor (which already published the new snapshot) and then calls `Emit`
/// outside the actor with the serialized snapshot.
#[cfg(feature = "ReactorWindSync")]
pub(in crate::IPC::WindAdvancedSync) async fn Fn<F>(
	Stats:&PerformanceStatsHandle,

	Emit:F,
) where
	F: Fn(&str, Value) -> bool, {

	if let Some(Payload) = Stats.Tick().await {
		let _ = Emit("mountain_performance_update", Payload);
	}
}

#[cfg(feature = "ReactorWindSync")]
use crate::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Handle::Handle as PerformanceStatsHandle;

use std::{
	sync::{Arc, Mutex},
	time::SystemTime,
};

use serde_json::Value;

use crate::IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats;
