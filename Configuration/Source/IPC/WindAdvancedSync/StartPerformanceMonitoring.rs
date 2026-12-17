//! Spawn the background performance-monitoring task: every 10 seconds,
//! refresh uptime/last-update stats and optionally emit
//! `mountain_performance_update` (gated by `LAND_PERF_EMIT`).
//!
//! The tick updates the counters and clones the snapshot while the
//! `performance_stats` guard is held, drops the guard, and only then emits:
//! Tauri delivers an event to Rust listeners on the emitting thread, so a
//! listener that re-enters `performance_stats` would otherwise deadlock
//! against the tick's own guard.
//! Implementation detail: `RefreshPerformance` is read by `Fn` alone (the tests
//! reach it through `super`), so it lives here rather than at its own address.

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde_json::Value;
use tauri::Emitter;
use tokio::time::interval;

use crate::IPC::{
	AdvancedFeatures::PerformanceStats::Struct as PerformanceStats,
	WindAdvancedSync::WindAdvancedSync,
};

pub(crate) async fn Fn(Sync:&WindAdvancedSync) {
	let performance_stats = Sync.performance_stats.clone();

	let runtime = Sync.runtime.clone();

	tokio::spawn(async move {
		let mut interval = interval(Duration::from_secs(10));

		loop {
			interval.tick().await;

			// Emit performance update - off by default. Same reasoning as
			// `mountain_sync_status_update`: no Sky subscriber, every emit cost
			// shared channel bandwidth. Set `LAND_PERF_EMIT=1` to opt in.
			RefreshPerformance(&performance_stats, |Event, Payload| {
				if std::env::var("LAND_PERF_EMIT").is_ok() {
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
	});
}

/// One monitoring tick: advance the uptime counters and emit
/// `mountain_performance_update`.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit` behind the environment gate, the tests pass a listener that
/// re-enters the state.
fn RefreshPerformance<F>(Stats:&Arc<Mutex<PerformanceStats>>, Emit:F)
where
	F: Fn(&str, Value) -> bool, {
	let Payload:Option<Value> = {
		let Ok(mut StatsGuard) = Stats.lock() else {
			return;
		};

		StatsGuard.last_update = SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap_or_default()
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

#[cfg(test)]
mod Test {

	use std::{
		sync::{Arc, Mutex},
		time::Duration,
	};

	use serde_json::Value;

	use super::RefreshPerformance;
	use crate::IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats;

	/// A tick that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn Stats() -> Arc<Mutex<PerformanceStats>> {
		Arc::new(Mutex::new(PerformanceStats {
			total_messages_sent:0,
			total_messages_received:0,
			average_processing_time_ms:0.0,
			peak_message_rate:0,
			error_count:0,
			last_update:0,
			connection_uptime:0,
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

		std::thread::spawn(move || {
			let ListenerStats = Arc::clone(&Stats);

			RefreshPerformance(&Stats, |_Event, Payload:Value| {
				let Reentered =
					ListenerStats.lock().expect("performance stats");

				let _ = Reentered.connection_uptime;

				assert_eq!(Payload["connection_uptime"], 10);

				true
			});

			let _ = Sender.send(());
		});

		tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("performance tick held performance_stats across emit")
			.expect("performance tick thread panicked");

		assert_eq!(
			Observer.lock().expect("performance stats").connection_uptime,
			10
		);
	}
}
