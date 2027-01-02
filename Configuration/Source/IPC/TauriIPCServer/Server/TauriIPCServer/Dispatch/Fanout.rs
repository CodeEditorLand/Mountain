//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout:: listener payload fanout for `IncomingMessage`
//! listener payload fanout for `IncomingMessage`
//!
//! ## Contract
//!
//! - `Fn` invokes every listener registered for the message's channel; the
//!   missing-channel notice is logged and listener errors are reported.
//! - Without `ReactorTauriFanout` each listener receives its own deep clone of
//!   the `serde_json::Value` payload while the listener read latch is held.
//! - With `ReactorTauriFanout` the payload is wrapped in one `Arc` shared by
//!   every listener, and callbacks run after the read latch is released, so a
//!   callback may register, remove or re-read listeners without deadlocking.
//! - With `ReactorTauriFanout` every fanout is also accounted through
//!   `Hosted::Execution::BestEffort`: a message delivered to at least one
//!   listener counts `delivered`; a channel with no listeners counts `dropped`
//!   with a `NoListeners` gap; each failing listener counts `failed` with a
//!   `ListenerFailed` gap. `Diagnostics::Snapshot()` exposes the counters and
//!   the bounded gap ring. Without `ReactorTauriFanout` the original
//!   `dev_log!`-only path is unchanged.
//!
//! ## Limits
//!
//! - A panicking callback is not caught; it unwinds through `Fn` as before.
//! - Under `ReactorTauriFanout` the callback list is copied before any callback
//!   runs, so a listener registered by a callback does not receive the message
//!   currently being fanned out.

/// Dispatches `Data` to the listeners registered for `Channel`.
///
/// Default path: each listener receives its own deep clone while the listener
/// read latch is held, and errors are logged inline as before.
#[cfg(not(feature = "ReactorTauriFanout"))]
pub(super) fn Fn(
	Listeners: &BBTreeMap<String, Vec<ListenerCallback>>,

	Channel: &str,

	Data: serde_json::Value,
) {
	if Listeners
		.read(Channel, |_, ChannelListeners| {
			for Callback in ChannelListeners {
				match Callback(Data.clone()) {
					Err(e) => {
						dev_log!(
							"ipc",
							"error: [TauriIPCServer] Error in listener for \
							 channel {}: {}",
							Channel,
							e
						);
					},

					Ok(_) => {},
				}
			}
		})
		.is_none()
	{
		dev_log!(
			"ipc",
			"[TauriIPCServer] No listeners found for channel: {}",
			Channel
		);
	}
}

/// Dispatches `Data` to the listeners registered for `Channel`, sharing one
/// `Arc` payload and invoking callbacks after releasing the read latch.
///
/// `ReportError` is called once per failing listener; a failure does not stop
/// later listeners.
#[cfg(feature = "ReactorTauriFanout")]
pub(super) fn Fn(
	Listeners: &BBTreeMap<String, Vec<ListenerCallback>>,

	Channel: &str,

	Data: serde_json::Value,

	mut ReportError: impl FnMut(String),
) {
	let Callbacks =
		Listeners.read(Channel, |_, ChannelListeners| ChannelListeners.clone());

	let Some(Callbacks) = Callbacks else {
		dev_log!(
			"ipc",
			"[TauriIPCServer] No listeners found for channel: {}",
			Channel
		);

		Diagnostics::Shared().RecordNoListeners(Channel);

		return;
	};

	if Callbacks.is_empty() {
		Diagnostics::Shared().RecordNoListeners(Channel);

		return;
	}

	let SharedData = Arc::new(Data);

	let mut AnySucceeded = false;

	for Callback in Callbacks {
		match Callback(Arc::clone(&SharedData)) {
			Ok(()) => {
				AnySucceeded = true;
			},

			Err(e) => {
				Diagnostics::Shared().RecordListenerFailure(Channel, &e);

				ReportError(e);
			},
		}
	}

	if AnySucceeded {
		Diagnostics::Shared().RecordDelivered();
	}
}

use super::*;

/// Bounded accounting for listener fanout under `ReactorTauriFanout`.
///
/// The fanout still returns `()` and reports listener errors through the
/// existing callback, so callers keep their shape; loss is now also visible
/// through `Hosted::Execution::BestEffort` counters and a bounded gap ring
/// instead of only a `dev_log!` line that release builds compile out.
#[cfg(feature = "ReactorTauriFanout")]
pub mod Diagnostics {
	use std::sync::{Mutex, MutexGuard, OnceLock};

	use ::Hosted::Execution::BestEffort::{Metrics, Outcome};
	use ::Reactor::Ring;

	/// Maximum gap entries retained by the bounded ring.
	pub const GAP_CAPACITY: usize = 64;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT: usize = 160;

	/// Why a fanout gap was recorded.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum GapKind {
		/// No listener was registered for the channel; the message was lost.
		NoListeners,

		/// One listener callback returned an error.
		ListenerFailed,
	}

	impl GapKind {
		/// The lowercase label of this gap kind.
		pub const fn as_str(self) -> &'static str {
			match self {
				Self::NoListeners => "no-listeners",

				Self::ListenerFailed => "listener-failed",
			}
		}
	}

	impl std::fmt::Display for GapKind {
		fn fmt(
			&self,

			Formatter: &mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str(self.as_str())
		}
	}

	/// One bounded fanout loss record.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Why the gap was recorded.
		pub kind: GapKind,

		/// Channel the message arrived on (clipped).
		pub channel: String,

		/// Human-readable detail (clipped).
		pub detail: String,

		/// Monotonic per-process gap sequence.
		pub sequence: u64,
	}

	/// Owned diagnostic snapshot of listener fanout.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters: `delivered` messages with at least one
		/// successful listener, `dropped` messages with no listeners, `failed`
		/// listener callbacks.
		pub metrics: Metrics,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted: u64,

		/// Retained gaps, oldest-first.
		pub last_gaps: Vec<Gap>,
	}

	/// Locked counters and the bounded gap ring.
	struct State {
		metrics: Metrics,

		gaps: Ring<Gap>,

		gap_sequence: u64,
	}

	/// Process-wide or locally owned fanout diagnostics.
	pub struct Recorder {
		state: Mutex<State>,
	}

	impl Recorder {
		/// Build empty diagnostics with the default bounded gap ring.
		pub fn New() -> Self {
			Self {
				state: Mutex::new(State {
					metrics: Metrics::new(),

					gaps: Ring::new(GAP_CAPACITY),

					gap_sequence: 0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every fanout.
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

		/// Count one message that reached at least one listener.
		pub fn RecordDelivered(&self) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::Delivered { value: () });
		}

		/// Count one message dropped because the channel has no listeners.
		pub fn RecordNoListeners(&self, Channel: &str) {
			let mut State = self.Lock();

			State.metrics.record(&Outcome::<()>::Dropped {
				reason: "no listeners registered for channel".to_string(),
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			// swallow-policy: justified: Vec::push returns unit; not a failure
			let _ = State.gaps.push(Gap {
				kind: GapKind::NoListeners,

				channel: Clip(Channel, TEXT_LIMIT),

				detail: "no listeners registered for channel; message dropped"
					.to_string(),

				sequence: Sequence,
			});
		}

		/// Count one failing listener callback and record its error.
		pub fn RecordListenerFailure(&self, Channel: &str, Error: &str) {
			let mut State = self.Lock();

			let ErrorText = Clip(Error, TEXT_LIMIT);

			State.metrics.record(&Outcome::<()>::Failed {
				error: ErrorText.clone(),

				attempts: 1,
			});

			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			// swallow-policy: justified: Vec::push returns unit; not a failure
			let _ = State.gaps.push(Gap {
				kind: GapKind::ListenerFailed,

				channel: Clip(Channel, TEXT_LIMIT),

				detail: ErrorText,

				sequence: Sequence,
			});
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot {
			let State = self.Lock();

			Snapshot {
				metrics: State.metrics,

				gaps_evicted: State.gaps.dropped(),

				last_gaps: State.gaps.iter().cloned().collect(),
			}
		}
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty fanout diagnostics with the default bounded ring.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide fanout diagnostics shared by every fanout.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide fanout diagnostics.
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
