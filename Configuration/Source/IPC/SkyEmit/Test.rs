//! # LibraryMountain::IPC::SkyEmit::Test: a payload that counts its own serialisations

#[cfg(test)]
mod Test {
	//! Tests prove the unselected measurement path never serialises, a compiled
	//! selected path serialises once, and builds without measurement cost
	//! nothing; they refuse to test tag selection without `Trace=sky-emit` in
	//! the process because selection is cached in a `OnceLock`.

	/// A payload that counts its own serialisations.
	///
	/// The counter is owned by the fixture rather than shared by the module, so
	/// two tests running in one process cannot read each other's count.
	#[derive(Clone)]
	struct CountedPayload {
		/// The value the payload serialises.
		Value: u32,

		/// How many times this payload has been serialised.
		Serialisations: Arc<AtomicUsize>,
	}

	impl Serialize for CountedPayload {
		fn serialize<S: serde::Serializer>(
			&self,

			Serializer: S,
		) -> Result<S::Ok, S::Error> {
			self.Serialisations.fetch_add(1, Ordering::SeqCst);

			self.Value.serialize(Serializer)
		}
	}

	/// Stand-in for the transport emit. A real emit serialises the payload
	/// exactly once, so the mock does the same and the count is the
	/// emission's own cost.
	fn MockEmit(Channel: &str, Payload: CountedPayload) -> Result<(), String> {
		assert_eq!(Channel, "sky://test/payload");

		serde_json::to_value(&Payload)
			.expect("mock emit serialises the payload");

		Ok(())
	}

	/// One emission serialises the payload once - for the transport. The
	/// measurement behind the `sky-emit` line is a second serialisation, and it
	/// is paid for only when the tag is selected; this fixture asserts the
	/// unselected construction, so it also asserts its own precondition.
	#[test]
	fn one_emission_serialises_the_payload_once() {
		assert!(
			!crate::IPC::DevLog::IsEnabled::Fn("sky-emit"),
			"run with Trace unset: this fixture asserts the unselected \
			 construction"
		);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		EmitMeasured(
			"sky://test/payload",
			CountedPayload { Serialisations: Serialisations.clone(), Value: 7 },
			MockEmit,
		)
		.unwrap();

		assert_eq!(
			Serialisations.load(Ordering::SeqCst),
			1,
			"only the transport serialises; measurement is unselected"
		);
	}

	/// A compiled measurement whose tag is not selected returns before
	/// serialising anything.
	#[cfg(all(feature = "trace", debug_assertions))]
	#[test]
	fn unselected_tag_measures_nothing() {
		assert!(
			!crate::IPC::DevLog::IsEnabled::Fn("sky-emit"),
			"run with Trace unset: this fixture asserts the unselected \
			 construction"
		);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations: Serialisations.clone(),
				Value: 7
			}),
			0
		);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}

	/// A selected measurement serialises once and reports the JSON length.
	///
	/// The tag list is cached in a `OnceLock`, so selection cannot be changed
	/// inside a running test process. This fixture therefore runs only in a
	/// process started with `Trace=sky-emit`:
	/// `Trace=sky-emit cargo test -p Mountain --features trace IPC::SkyEmit --
	/// --ignored`.
	#[cfg(all(feature = "trace", debug_assertions))]
	#[test]
	#[ignore = "requires Trace=sky-emit in the test process"]
	fn selected_tag_measures_once() {
		assert!(crate::IPC::DevLog::IsEnabled::Fn("sky-emit"));

		assert_eq!(PayloadBytes(&json!({ "a": 1 })), 7);

		let Serialisations = Arc::new(AtomicUsize::new(0));

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations: Serialisations.clone(),
				Value: 7
			}),
			1
		);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 1);
	}

	/// Where measurement is not compiled, it costs nothing and reports `0`.
	#[cfg(not(all(feature = "trace", debug_assertions)))]
	#[test]
	fn measurement_is_not_compiled() {
		let Serialisations = Arc::new(AtomicUsize::new(0));

		assert_eq!(
			PayloadBytes(&CountedPayload {
				Serialisations: Serialisations.clone(),
				Value: 7
			}),
			0
		);

		assert_eq!(Serialisations.load(Ordering::SeqCst), 0);
	}

	/// A failed logged emit is a `Failed` outcome with a bounded gap carrying
	/// the channel and error text, and a per-channel failure count.
	#[cfg(feature = "ReactorBestEffort")]
	#[test]
	fn failed_emit_records_gap_and_counter() {
		use crate::IPC::SkyEmit::EmitMeasured::Diagnostics;

		let Before = Diagnostics::Snapshot();

		let Channel = "sky://test/emit-failure-diagnostics";

		assert_eq!(
			EmitMeasured(Channel, json!({ "a": 1 }), |_, _| {
				Err("renderer gone".to_string())
			}),
			Err("renderer gone".to_string())
		);

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.failed >= Before.metrics.failed + 1);

		assert!(After.last_gaps.iter().any(|Gap| {
			Gap.channel == Channel && Gap.error.contains("renderer gone")
		}));

		assert_eq!(After.per_channel_failed.get(Channel).copied(), Some(1));
	}

	/// A successful logged emit counts `delivered` and records no gap.
	#[cfg(feature = "ReactorBestEffort")]
	#[test]
	fn successful_emit_counts_delivered_without_gap() {
		use crate::IPC::SkyEmit::EmitMeasured::Diagnostics;

		let Before = Diagnostics::Snapshot();

		let Channel = "sky://test/emit-success-diagnostics";

		EmitMeasured(Channel, json!({ "ok": true }), |_, _| Ok(())).unwrap();

		let After = Diagnostics::Snapshot();

		assert!(After.metrics.delivered >= Before.metrics.delivered + 1);

		assert!(!After.last_gaps.iter().any(|Gap| Gap.channel == Channel));
	}

	/// The failed-emit gap ring and the per-channel failure map are both
	/// bounded; overflow is counted rather than growing memory.
	#[cfg(feature = "ReactorBestEffort")]
	#[test]
	fn failed_emit_gap_ring_and_channel_map_are_bounded() {
		use crate::IPC::SkyEmit::EmitMeasured::Diagnostics;

		let Recorder = Diagnostics::New();

		let Total = (Diagnostics::GAP_CAPACITY + 8) as u64;

		for _ in 0..Total {
			Recorder.RecordFailed("sky://test/bounded", "boom");
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.metrics.failed, Total);

		assert_eq!(Snapshot.last_gaps.len(), Diagnostics::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, 8);

		assert_eq!(
			Snapshot.per_channel_failed.get("sky://test/bounded").copied(),
			Some(Total)
		);

		for Index in 0..(Diagnostics::CHANNEL_CAPACITY + 5) {
			Recorder.RecordFailed(&format!("sky://test/channel-{Index}"), "x");
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(
			Snapshot.per_channel_failed.len(),
			Diagnostics::CHANNEL_CAPACITY
		);

		assert!(Snapshot.channels_omitted > 0);
	}

	use std::sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	};

	use serde_json::json;

	use super::*;
}

use serde::Serialize;

use crate::IPC::SkyEmit::{
	EmitMeasured::Fn as EmitMeasured,
	PayloadBytes::Fn as PayloadBytes,
};
