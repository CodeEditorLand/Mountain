//! # LibraryMountain::IPC::WindAdvancedSync::Operations::StartPerformanceMonitoring: 10 s
//! performance tick
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync)`: spawns a Tokio task that every 10 seconds
//!   calls `RefreshPerformance` with an emit sink gated by `LAND_PERF_EMIT`.
//! - `RefreshPerformance::Fn(Stats:&Arc<Mutex<PerformanceStats>>, Emit:F)`:
//!   locks the stats, stamps `last_update` in milliseconds, adds 10 to
//!   `connection_uptime`, serialises the snapshot and calls `Emit` with
//!   `"mountain_performance_update"` after the guard is dropped.
//! - `MUST` release the `performance_stats` guard before calling `Emit`
//!   (mechanism: the snapshot is built inside the block and `Emit` runs after
//!   it).
//!
//! ## Limits
//!
//! - The sink emits only while `LAND_PERF_EMIT` is set; without it the tick
//!   still advances the counters.
//! - Does not retry a failed emit and runs until the task is cancelled.
//! - A poisoned stats lock skips the tick (mechanism: `let Ok(..) = ... else
//!   return`).
//!
//! Implementation detail: `RefreshPerformance` is private and called only by
//! `Fn` and the `Test` module.
//! Test harness: `Test` proves the tick returns while a listener re-locks
//! `performance_stats`; test names stay identities.

#[path = "StartPerformanceMonitoring/RefreshPerformance.rs"]
pub mod RefreshPerformance;

/// Spawns the 10 s performance-monitor task for `Sync`.
#[cfg(not(feature = "ReactorWindSync"))]
pub(crate) async fn Fn(Sync: &WindAdvancedSync) {
	let performance_stats = Sync.performance_stats.clone();

	let runtime = Sync.runtime.clone();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut interval = interval(Duration::from_secs(10));

			loop {
				interval.tick().await;

				// Emit performance update - off by default. Same reasoning as
				// `mountain_sync_status_update`: no Sky subscriber, every emit
				// cost shared channel bandwidth. Set `LAND_PERF_EMIT=1` to opt
				// in.
				RefreshPerformance::Fn(&performance_stats, |Event, Payload| {
					if Hosted::Environment::Read::String("LAND_PERF_EMIT")
						.is_some()
					{
						runtime
							.Environment
							.ApplicationHandle
							.emit(Event, Payload)
							.is_ok()
					} else {
						false
					}
				});
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

/// Reactor mode: spawns the same 10 s timer task, but each tick sends the typed
/// `Tick` command to the performance-stats reactor instead of locking shared
/// state. The `LAND_PERF_EMIT` gate is read once per task, before the loop,
/// and the Tauri emit runs after the actor reply.
#[cfg(feature = "ReactorWindSync")]
pub(crate) async fn Fn(Sync: &WindAdvancedSync) {
	let performance_stats = Sync.performance_stats.clone();

	let runtime = Sync.runtime.clone();

	let EmitEnabled =
		Hosted::Environment::Read::String("LAND_PERF_EMIT").is_some();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut interval = interval(Duration::from_secs(10));

			loop {
				interval.tick().await;

				RefreshPerformance::Fn(&performance_stats, |Event, Payload| {
					if EmitEnabled {
						runtime
							.Environment
							.ApplicationHandle
							.emit(Event, Payload)
							.is_ok()
					} else {
						false
					}
				})
				.await;
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

/// Proves a performance tick completes while its `Emit` listener re-locks the
/// stats mutex; it refuses a tick that holds the guard across `Emit`.
#[cfg(all(test, not(feature = "ReactorWindSync")))]
mod Test {
	/// A tick that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const Bound: Duration = Duration::from_secs(2);

	/// Builds a zeroed `PerformanceStats` holder for the test.
	fn Stats() -> Arc<Mutex<PerformanceStats>> {
		Arc::new(Mutex::new(PerformanceStats {
			average_processing_time_ms: 0.0,
			connection_uptime: 0,
			error_count: 0,
			last_update: 0,
			peak_message_rate: 0,
			total_messages_received: 0,
			total_messages_sent: 0,
		}))
	}

	/// `mountain_performance_update` reaches the stats holder, which reads
	/// `performance_stats` to answer. Tauri delivers the event to listeners on
	/// the emitting thread, so the listener below runs inside `emit`; if the
	/// tick still holds that guard, both wait forever.
	#[tokio::test]
	async fn performance_tick_survives_a_listener_that_reenters_the_guard() {
		let Stats = Stats();

		let Observer = Arc::clone(&Stats);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
			let ListenerStats = Arc::clone(&Stats);

			RefreshPerformance(&Stats, |_Event, Payload: Value| {
				let Reentered =
					ListenerStats.lock().expect("performance stats");

				let _ = Reentered.connection_uptime;

				assert_eq!(Payload["connection_uptime"], 10);

				true
			});

			let _ = Sender.send(());
		})
		.expect("Hosted thread spawn");

		tokio::time::timeout(Bound, Receiver)
			.await
			.expect("performance tick held performance_stats across emit")
			.expect("performance tick thread panicked");

		assert_eq!(
			Observer.lock().expect("performance stats").connection_uptime,
			10
		);
	}

	use std::{
		sync::{Arc, Mutex},
		time::Duration,
	};

	use serde_json::Value;

	use super::RefreshPerformance::Fn as RefreshPerformance;
	use crate::IPC::AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats;
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde_json::Value;
use tauri::Emitter;
use tokio::time::interval;

use crate::IPC::{
	AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	WindAdvancedSync::UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
};
