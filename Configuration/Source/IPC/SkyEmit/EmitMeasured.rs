//! # LibraryMountain::IPC::SkyEmit::EmitMeasured: measure, emit, then log - the body of [`LogSkyEmit`]

/// Measure, emit, then log - the body of [`LogSkyEmit`].
///
/// The emit is a closure rather than a handle because the transport is
/// swappable: the counting test in this file stands in for the transport
/// and records what a real emit costs.
///
/// Under `ReactorBestEffort` every call is also counted as a
/// `Hosted::Execution::BestEffort::Outcome::Outcome` (`Delivered` or `Failed`); a failed
/// emit records a bounded gap carrying the channel and error text in
/// [`Diagnostics`]. Both the delivered trace and the delivery failure are
/// structured diagnostic events: the trace is compile-time gated on
/// `debug_assertions`, the failure is always counted by
/// `Hosted::Diagnostic` and still reaches the legacy `dev_log!` output through
/// the sink installed in `IPC::DevLog::Sink::InitEager`.
pub(in crate::IPC::SkyEmit) fn Fn<P, E>(
	Channel: &str,

	Payload: P,

	Emit: E,
) -> Result<(), String>
where
	P: Serialize,
	E: FnOnce(&str, P) -> Result<(), String>, {
	let Bytes = PayloadBytes(&Payload);

	match Emit(Channel, Payload) {
		Ok(()) => {
			#[cfg(feature = "ReactorBestEffort")]
			Diagnostics::Shared().RecordDelivered();

			Hosted::Diagnostic_Verbose!(
				Hosted::Diagnostic::Code::MountainSkyEmitDelivered,

				"[SkyEmit] ok channel={} bytes={}",

				Channel,

				Bytes;
				"bytes" => Bytes,

				"channel" => Channel
			);

			Ok(())
		},

		Err(Error) => {
			#[cfg(feature = "ReactorBestEffort")]
			Diagnostics::Shared().RecordFailed(Channel, &Error);

			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,

				"[SkyEmit] fail channel={} bytes={} error={}",

				Channel,

				Bytes,

				Error;
				"bytes" => Bytes,

				"channel" => Channel,

				"error" => Error
			);

			Err(Error)
		},
	}
}

/// Bounded accounting for the logged renderer emit wrapper under
/// `ReactorBestEffort`.
///
/// `dev_log!` is compiled out in release builds, so without this a failed
/// `LogSkyEmit` was invisible in production. The counters and gaps live in
/// process-wide state reachable through [`Diagnostics::Snapshot`]; the gap
/// ring and the per-channel failure map are both bounded.
#[cfg(feature = "ReactorBestEffort")]
pub mod Diagnostics {
	use std::sync::{Mutex, MutexGuard, OnceLock};

	use ::Hosted::Execution::BestEffort::{Metrics::Metrics, Outcome::Outcome};
	use ::Reactor::Ring::Ring;

	/// Maximum failed-emit gap entries retained by the bounded ring.
	pub const GAP_CAPACITY: usize = 64;

	/// Maximum distinct channels tracked in `per_channel_failed`.
	pub const CHANNEL_CAPACITY: usize = 128;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT: usize = 160;

	/// One bounded record of a failed renderer emit.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Renderer channel the emit targeted (clipped).
		pub channel: String,

		/// Transport error text (clipped).
		pub error: String,

		/// Monotonic per-process gap sequence.
		pub sequence: u64,
	}

	/// Owned diagnostic snapshot of the logged renderer emit wrapper.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters: `delivered` successful emits, `failed`
		/// emits whose transport returned an error.
		pub metrics: Metrics,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted: u64,

		/// Retained failed-emit gaps, oldest-first.
		pub last_gaps: Vec<Gap>,

		/// Failed emit count per channel, bounded to `CHANNEL_CAPACITY`
		/// distinct channels.
		pub per_channel_failed: BBTreeMap<String, u64>,

		/// Failures on channels that could not be added to the per-channel map
		/// because it was already at `CHANNEL_CAPACITY`.
		pub channels_omitted: u64,
	}

	/// Locked counters, gap ring and per-channel failure map.
	struct State {
		metrics: Metrics,

		gaps: Ring<Gap>,

		gap_sequence: u64,

		per_channel_failed: BBTreeMap<String, u64>,

		channels_omitted: u64,
	}

	/// Process-wide or locally owned emit diagnostics.
	pub struct Recorder {
		state: Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded ring and map.
		pub fn New() -> Self {
			Self {
				state: Mutex::new(State {
					metrics: Metrics::new(),

					gaps: Ring::new(GAP_CAPACITY),

					gap_sequence: 0,

					per_channel_failed: BBTreeMap::new(),

					channels_omitted: 0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every logged emit.
		pub fn Shared() -> &'static Self {
			static SHARED: OnceLock<Recorder> = OnceLock::new();

			SHARED.get_or_init(Self::New)
		}

		/// Lock the state, recovering from a poisoned mutex without panicking.
		fn Lock(&self) -> MutexGuard<'_, State> {
			match self.state.lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			}
		}

		/// Count one emit the renderer transport accepted.
		pub fn RecordDelivered(&self) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::Delivered { value: () });
		}

		/// Count one emit the renderer transport rejected and record a bounded
		/// gap with the channel and error text.
		pub fn RecordFailed(&self, Channel: &str, Error: &str) {
			let mut State = self.Lock();

			let ErrorText = Clip(Error, TEXT_LIMIT);

			State.metrics.record(&Outcome::<()>::Failed {
				error: ErrorText.clone(),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				channel: Clip(Channel, TEXT_LIMIT),

				error: ErrorText,

				sequence: Sequence,
			});

			let Key = Clip(Channel, TEXT_LIMIT);

			if let Some(Count) = State.per_channel_failed.get_mut(&Key) {
				*Count = Count.saturating_add(1);
			} else if State.per_channel_failed.len() < CHANNEL_CAPACITY {
				let _ = State.per_channel_failed.entry(Key).or_insert(1);
			} else {
				State.channels_omitted =
					State.channels_omitted.saturating_add(1);
			}
		}

		/// Take an owned snapshot of counters, retained gaps and per-channel
		/// failure counts.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics: State.metrics,

				gaps_evicted: State.gaps.dropped(),

				last_gaps: State.gaps.iter().cloned().collect(),

				per_channel_failed: State.per_channel_failed.clone(),

				channels_omitted: State.channels_omitted,
			}
		}
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty emit diagnostics with the default bounded ring and map.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide emit diagnostics shared by every logged emit.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide emit diagnostics.
	pub fn Snapshot() -> Snapshot { Shared().Snapshot() }

	/// Clip `Value` to at most `Limit` bytes on a character boundary, appending
	/// an ellipsis when truncated.
	fn Clip(Value: &str, Limit: usize) -> String {
		if Value.len() <= Limit {
			return Value.to_string();
		}

		let mut End = Limit;

		while End > 0 && !Value.is_char_boundary(End) {
			End -= 1;
		}

		format!("{}…", &Value[..End])
	}
}

use serde::Serialize;
use bbtree::unsync::BBTreeMap;

use crate::IPC::SkyEmit::PayloadBytes::Fn as PayloadBytes;
