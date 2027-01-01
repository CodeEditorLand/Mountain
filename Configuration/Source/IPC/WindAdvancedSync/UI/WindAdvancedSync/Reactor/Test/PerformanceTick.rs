//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::PerformanceTick: test_performance_tick

use std::{
	sync::Mutex,
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

use crate::IPC::{
	AdvancedFeatures::PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	WindAdvancedSync::{
		Operations::StartPerformanceMonitoring::RefreshPerformance::Fn as RefreshPerformance,
		UI::WindAdvancedSync::Reactor::PerformanceStats::Handle::Handle as PerformanceStatsHandle,
	},
};

#[test]
fn test_performance_tick() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Stats = PerformanceStatsHandle::new();

		let Initial = Stats.Snapshot();

		assert_eq!(Initial.connection_uptime, 0);

		assert_eq!(Initial.last_update, 0);

		assert_eq!(Initial.total_messages_sent, 0);

		assert_eq!(Initial.average_processing_time_ms, 0.0);

		let Before = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_millis() as u64;

		let Payload = Stats.Tick().await.expect("serialized stats");

		assert_eq!(Payload["connection_uptime"], 10);

		assert!(
			Payload["last_update"].as_u64().expect("last_update") >= Before
		);

		assert_eq!(Payload["total_messages_sent"], 0);

		assert_eq!(Payload["total_messages_received"], 0);

		assert_eq!(Payload["peak_message_rate"], 0);

		assert_eq!(Payload["error_count"], 0);

		assert_eq!(Payload["average_processing_time_ms"], 0.0);

		let First = Stats.Snapshot();

		assert_eq!(First.connection_uptime, 10);

		assert_eq!(
			First.last_update,
			Payload["last_update"].as_u64().expect("last_update")
		);

		// The snapshot taken before the tick is immutable.
		assert_eq!(Initial.connection_uptime, 0);

		assert_eq!(Initial.last_update, 0);

		// Second tick accumulates uptime and advances last_update.
		let SecondPayload = Stats.Tick().await.expect("serialized stats");

		assert_eq!(SecondPayload["connection_uptime"], 20);

		assert!(
			SecondPayload["last_update"].as_u64().expect("last_update")
				>= First.last_update
		);

		assert_eq!(Stats.Read(|Snapshot| Snapshot.connection_uptime), 20);

		// Tick preserves non-monitored counters seeded in the initial state.
		let Seeded = PerformanceStatsHandle::WithState(PerformanceStats {
			average_processing_time_ms: 2.5,

			connection_uptime: 40,

			error_count: 3,

			last_update: 1,

			peak_message_rate: 5,

			total_messages_received: 7,

			total_messages_sent: 9,
		});

		let SeededPayload = Seeded.Tick().await.expect("serialized stats");

		assert_eq!(SeededPayload["connection_uptime"], 50);

		assert_eq!(SeededPayload["average_processing_time_ms"], 2.5);

		assert_eq!(SeededPayload["error_count"], 3);

		assert_eq!(SeededPayload["peak_message_rate"], 5);

		assert_eq!(SeededPayload["total_messages_received"], 7);

		assert_eq!(SeededPayload["total_messages_sent"], 9);

		assert!(
			SeededPayload["last_update"].as_u64().expect("last_update") > 1
		);

		// RefreshPerformance wrapper: emits the expected event with the
		// serialized payload and a re-entrant listener can read the snapshot.
		let Wrapper = PerformanceStatsHandle::new();

		let Events: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());

		let Listener = Wrapper.clone();

		RefreshPerformance(&Wrapper, |Event, Payload: Value| {
			assert_eq!(
				Listener.Read(|Snapshot| Snapshot.connection_uptime),
				10
			);

			assert_eq!(Payload["connection_uptime"], 10);

			Events.lock().expect("events").push((Event.to_string(), Payload));

			true
		})
		.await;

		{
			let Recorded = Events.lock().expect("events");

			assert_eq!(Recorded.len(), 1);

			assert_eq!(Recorded[0].0, "mountain_performance_update");

			assert_eq!(Recorded[0].1["connection_uptime"], 10);
		}
	});
}
