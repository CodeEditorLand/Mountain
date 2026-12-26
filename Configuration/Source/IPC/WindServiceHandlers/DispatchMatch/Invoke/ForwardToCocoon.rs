//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ForwardToCocoon: forward an IPC command to Cocoon
//!
//! ## Contract
//!
//! - `forward_to_cocoon!(tag, command, Arguments)` forwards one IPC command and
//!   its arguments to Cocoon's `cocoon-main` gRPC endpoint.
//! - With `ReactorBestEffort` off the macro keeps the original path: a 10
//!   second `SendRequest`, `Ok(Value::Null)` on any RPC failure, and a typed
//!   `Discard::Ack("CocoonDisconnected")` when Cocoon is disconnected.
//! - With `ReactorBestEffort` on, request-shaped commands never degrade to
//!   `Ok(Value::Null)`: a timeout, RPC error, delivery error or disconnect
//!   records a bounded gap in `Accounting::Shared()` and returns a structured
//!   `Err` naming the domain, command, reason, error detail and gap totals.
//! - With `ReactorBestEffort` on, notification/event-shaped commands (the
//!   `ReactorCoverage::Shape::IsNotification` heuristic, or the same heuristic
//!   in `Classify` when coverage is off) are submitted to the bounded
//!   `ReactorBestEffort` notification proactor. An accepted submission answers
//!   a typed `Discard::Ack("CocoonNotificationQueued")`; a non-accepted outcome
//!   records a bounded degraded gap and answers a typed
//!   `Discard::Ack("CocoonNotificationDegraded")`.
//! - `Deferred::Rejected` (under `ReactorCoverage`) turns a Cocoon rejection of
//!   a `NodeDeferred` command into a structured `Err` for requests and a
//!   recorded degraded ack for notifications/events.
//!
//! ## Limits
//!
//! - The accounting ring retains at most `Accounting::GAP_CAPACITY` gaps and
//!   clips text fields to `Accounting::TEXT_LIMIT` bytes; totals stay
//!   cumulative and saturate.
//! - Notification forwarding is fire-and-forget through the proactor; request
//!   forwarding still awaits one 10 second `SendRequest`.
//!
//! ## Test harness
//!
//! `Test` (under `ReactorBestEffort`) proves request failures are structured
//! errors while notification degradation is a typed ack with bounded gap
//! accounting; `DeferredTest` (under `ReactorCoverage`) proves the deferred
//! fallback distinguishes requests from notifications.

/// Forwards an IPC command and arguments to Cocoon's gRPC endpoint. With
/// `ReactorBestEffort` off it answers `null` when Cocoon is disconnected or the
/// request fails; with the feature on requests return structured errors and
/// notifications record bounded degraded acks.
macro_rules! forward_to_cocoon {

	($tag:literal, $command:ident, $Arguments:ident) => {{
		#[cfg(feature = "ReactorBestEffort")]
		{
			$crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Forward::Send(
				$tag,

				::std::convert::AsRef::<str>::as_ref(&$command),

				Utilities::Wire::CocoonPayload::Fn($Arguments),
			)
			.await
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			dev_log!("ipc", "{}: {} (→ Cocoon)", $tag, $command);

			let Payload = Utilities::Wire::CocoonPayload::Fn($Arguments);

			// Non-blocking check - `IsClientConnected` is a cheap read of the
			// shared connection-pool map (no RPC). When Cocoon is gone we
			// return the fallback immediately instead of paying the old
			// 3-second WaitForClientConnection that serialized boot-time RPC
			// and left dead-channel SendRequest running against a disconnected
			// endpoint.
			if crate::Vine::Client::Connection::IsClientConnected::Fn("cocoon-main")

			{
				Ok(crate::Vine::Client::Dispatch::SendRequest::Fn(
					"cocoon-main",

					$command.to_string(),

					Payload,

					10_000,
				)
				.await
				.unwrap_or(Value::Null))
			} else {
				dev_log!(
					"ipc",

					"{}: Cocoon disconnected - returning Null fallback",

					$tag
				);

				Discard::Ack::Fn(Reason::New("CocoonDisconnected"))
			}
		}
	}};
}

/// Bounded degradation accounting for Cocoon forwarding under
/// `ReactorBestEffort`.
///
/// `dev_log!` is compiled out in release builds, so without this a failed
/// forwarded request or degraded notification would be invisible. Counters and
/// gaps live in process-wide state reachable through [`Accounting::Snapshot`];
/// the gap ring and clipped text fields are bounded.
#[cfg(feature = "ReactorBestEffort")]
pub mod Accounting {
	use std::sync::{Mutex, MutexGuard, OnceLock};

	use ::Reactor::{
		BestEffort::{Metrics, Outcome},
		Ring,
	};

	/// Maximum forwarding gap entries retained by the bounded ring.
	pub const GAP_CAPACITY:usize = 64;

	/// Maximum bytes retained for one clipped text field.
	pub const TEXT_LIMIT:usize = 160;

	/// Whether a forwarded command was a request or a notification.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Kind {
		/// A result-bearing request whose failure is returned as `Err`.
		Request,

		/// A fire-and-forget notification whose failure is acknowledged as
		/// degraded.
		Notification,
	}

	impl Kind {
		/// The lowercase label of this kind.
		pub const fn as_str(self) -> &'static str {
			match self {
				Self::Request => "request",

				Self::Notification => "notification",
			}
		}
	}

	/// One bounded record of a forwarded command that did not succeed.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Gap {
		/// Domain tag of the forwarding call site (for example `"file"`).
		pub domain:String,

		/// Forwarded IPC command (clipped).
		pub command:String,

		/// Whether the command was a request or a notification.
		pub kind:Kind,

		/// Static reason code (for example `"CocoonDisconnected"`).
		pub reason:&'static str,

		/// Human-readable error detail (clipped).
		pub detail:String,

		/// Monotonic per-recorder gap sequence.
		pub sequence:u64,
	}

	/// Owned diagnostic snapshot of Cocoon forwarding degradation.
	#[derive(Debug, Clone, Default, PartialEq, Eq)]
	pub struct Snapshot {
		/// Typed outcome counters: request failures count `failed`, degraded
		/// notifications count `degraded`.
		pub metrics:Metrics,

		/// Cumulative forwarded request failures.
		pub request_failures:u64,

		/// Cumulative forwarded notifications acknowledged as degraded.
		pub notification_degraded:u64,

		/// Gap entries evicted from the bounded ring.
		pub gaps_evicted:u64,

		/// Retained gaps, oldest-first.
		pub last_gaps:Vec<Gap>,
	}

	/// Locked counters and bounded gap ring.
	struct State {
		metrics:Metrics,

		request_failures:u64,

		notification_degraded:u64,

		gaps:Ring<Gap>,

		gap_sequence:u64,
	}

	/// Process-wide or locally owned forwarding diagnostics.
	pub struct Recorder {
		state:Mutex<State>,
	}

	impl Recorder {
		/// Build empty forwarding diagnostics with the bounded gap ring.
		pub fn New() -> Self {
			Self {
				state:Mutex::new(State {
					metrics:Metrics::new(),

					request_failures:0,

					notification_degraded:0,

					gaps:Ring::new(GAP_CAPACITY),

					gap_sequence:0,
				}),
			}
		}

		/// The process-wide diagnostics shared by every forwarding call site.
		pub fn Shared() -> &'static Self {
			static SHARED:OnceLock<Recorder> = OnceLock::new();

			SHARED.get_or_init(Self::New)
		}

		/// Lock the state, recovering from a poisoned mutex without panicking.
		fn Lock(&self) -> MutexGuard<'_, State> {
			match self.state.lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			}
		}

		/// Record one failed forwarded request and return the snapshot after
		/// recording.
		pub fn RecordRequestFailure(
			&self,

			Domain:&str,

			Command:&str,

			Reason:&'static str,

			Detail:&str,
		) -> Snapshot {
			let mut State = self.Lock();

			State.request_failures = State.request_failures.saturating_add(1);

			State.metrics.record(&Outcome::<()>::Failed {
				error:Clip(Detail, TEXT_LIMIT),

				attempts:1,
			});

			Self::Push(
				&mut State,

				Domain,

				Command,

				Kind::Request,

				Reason,

				Detail,
			);

			Self::Take(&State)
		}

		/// Record one degraded forwarded notification and return the snapshot
		/// after recording.
		pub fn RecordNotificationDegraded(
			&self,

			Domain:&str,

			Command:&str,

			Reason:&'static str,

			Detail:&str,
		) -> Snapshot {
			let mut State = self.Lock();

			State.notification_degraded =
				State.notification_degraded.saturating_add(1);

			State.metrics.record(&Outcome::<()>::Degraded {
				value:(),

				fallback:Clip(Detail, TEXT_LIMIT),
			});

			Self::Push(
				&mut State,

				Domain,

				Command,

				Kind::Notification,

				Reason,

				Detail,
			);

			Self::Take(&State)
		}

		/// Push one clipped gap into the bounded ring.
		fn Push(
			State:&mut State,

			Domain:&str,

			Command:&str,

			Kind:Kind,

			Reason:&'static str,

			Detail:&str,
		) {
			State.gap_sequence = State.gap_sequence.saturating_add(1);

			let Sequence = State.gap_sequence;

			let _ = State.gaps.push(Gap {
				domain:Clip(Domain, TEXT_LIMIT),

				command:Clip(Command, TEXT_LIMIT),

				kind:Kind,

				reason:Reason,

				detail:Clip(Detail, TEXT_LIMIT),

				sequence:Sequence,
			});
		}

		/// Build an owned snapshot from locked state.
		fn Take(State:&State) -> Snapshot {
			Snapshot {
				metrics:State.metrics,

				request_failures:State.request_failures,

				notification_degraded:State.notification_degraded,

				gaps_evicted:State.gaps.dropped(),

				last_gaps:State.gaps.iter().cloned().collect(),
			}
		}

		/// Take an owned snapshot of counters and retained gaps.
		pub fn Snapshot(&self) -> Snapshot { Self::Take(&self.Lock()) }
	}

	impl Default for Recorder {
		fn default() -> Self { Self::New() }
	}

	/// Build empty forwarding diagnostics with the default bounded ring.
	pub fn New() -> Recorder { Recorder::New() }

	/// The process-wide forwarding diagnostics shared by every forwarding call
	/// site.
	pub fn Shared() -> &'static Recorder { Recorder::Shared() }

	/// Take an owned snapshot of the process-wide forwarding diagnostics.
	pub fn Snapshot() -> Snapshot { Shared().Snapshot() }

	/// Clip `Value` to at most `Limit` bytes on a character boundary, appending
	/// an ellipsis when truncated.
	fn Clip(Value:&str, Limit:usize) -> String {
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

/// Notification versus request classification for forwarded commands under
/// `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub mod Classify {
	/// Telemetry event namespaces that are always fire-and-forget
	/// notifications.
	pub const NOTIFICATION_NAMESPACES:&[&str] =
		&["telemetry", "telemetryAppender", "customEndpointTelemetry"];

	/// Logger methods that emit an event instead of answering a query.
	pub const LOGGER_EVENT_METHODS:&[&str] = &[
		"log",

		"info",

		"debug",

		"trace",

		"warn",

		"error",

		"critical",

		"flush",

		"onDidChangeLogLevel",

		"logLevelChanged",
	];

	/// Split `Command` into its leading namespace and trailing method segments.
	pub fn Split(Command:&str) -> (&str, &str) {
		let Namespace = match Command
			.find(|Character| Character == ':' || Character == '.')

		{
			Some(Index) => &Command[..Index],

			None => Command,
		};

		let Method = match Command
			.rfind(|Character| Character == ':' || Character == '.')

		{
			Some(Index) => &Command[Index + 1..],

			None => Command,
		};

		(Namespace, Method)
	}

	/// Whether `Command` is a notification/event rather than a request.
	///
	/// Delegates to `ReactorCoverage::Shape::IsNotification` when the coverage
	/// feature is compiled in so both owners classify identically; otherwise
	/// applies the same documented heuristic locally.
	pub fn IsNotification(Command:&str) -> bool {
		#[cfg(feature = "ReactorCoverage")]
		{
			crate::IPC::ReactorCoverage::Shape::IsNotification::Fn(Command)
		}

		#[cfg(not(feature = "ReactorCoverage"))]
		{
			let (Namespace, Method) = Split(Command);

			if NOTIFICATION_NAMESPACES.contains(&Namespace) {
				return true;
			}

			if (Namespace == "logger" || Namespace == "log")

				&& LOGGER_EVENT_METHODS.contains(&Method)

			{
				return true;
			}

			Method.starts_with("onDid")

				|| Method.starts_with("$on")

				|| Method.starts_with("notify")

				|| Method.starts_with("emit")

				|| Method.starts_with("fire")

				|| Method.ends_with("Changed")

				|| Method.ends_with("Event")

				|| Method.ends_with("Notification")
		}
	}
}

/// Structured request errors and explicit degraded notification acks for
/// forwarded commands under `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub mod Failure {
	use serde_json::Value;

	use Store::Foundation::Discard::{self, Reason::Struct as Reason};

	use super::Accounting;

	/// Map a Vine forwarding error to a static reason code.
	pub fn ReasonOf(Error:&Vine::Error::VineError::Enum) -> &'static str {
		use Vine::Error::{
			Delivery::Enum as Delivery,
			VineError::Enum as VineError,
		};

		match Error {
			VineError::RequestTimeout { .. } => "CocoonRequestTimeout",

			VineError::RPCError(_) => "CocoonRPCError",

			VineError::ClientNotConnected(_) => "CocoonDisconnected",

			VineError::ConnectionFailed { .. }

			| VineError::ConnectionLost(_) => "CocoonConnectionLost",

			VineError::RequestCanceled { .. } => "CocoonRequestCanceled",

			VineError::Delivery(Delivery::Timeout { .. }) => {
				"CocoonDeliveryTimeout"
			},

			VineError::Delivery(_) => "CocoonDeliveryError",

			VineError::MessageTooLarge { .. } => "CocoonMessageTooLarge",

			VineError::SerializationError(_) => "CocoonSerializationError",

			VineError::TonicTransportError(_) => "CocoonTransportError",

			_ => "CocoonRequestFailed",
		}
	}

	/// Record a failed forwarded request and build its structured error naming
	/// the reason, domain, command, route, detail and gap accounting.
	pub fn RequestFailed(
		Domain:&str,

		Command:&str,

		ReasonCode:&'static str,

		Detail:&str,
	) -> Result<Value, String> {
		let Snapshot = Accounting::Shared()
			.RecordRequestFailure(Domain, Command, ReasonCode, Detail);

		crate::dev_log!(
			"ipc",

			"warn: IPC forward to Cocoon failed: reason='{}' domain='{}' \
			 command='{}' detail='{}' gap_total={} gap_retained={} \
			 gaps_evicted={}",
			ReasonCode,

			Domain,

			Command,

			Detail,

			Snapshot.metrics.total(),

			Snapshot.last_gaps.len(),

			Snapshot.gaps_evicted
		);

		Err(format!(
			"IPC forward to Cocoon failed: reason='{}' domain='{}' \
			 command='{}' route='cocoon-main' kind=request detail='{}' \
			 gap_total={} gap_retained={} gaps_evicted={}",
			ReasonCode,

			Domain,

			Command,

			Detail,

			Snapshot.metrics.total(),

			Snapshot.last_gaps.len(),

			Snapshot.gaps_evicted
		))
	}

	/// Record a degraded forwarded notification and answer a typed null
	/// acknowledgement.
	pub fn NotificationDegraded(
		Domain:&str,

		Command:&str,

		ReasonCode:&'static str,

		Detail:&str,
	) -> Result<Value, String> {
		let Snapshot = Accounting::Shared()
			.RecordNotificationDegraded(Domain, Command, ReasonCode, Detail);

		crate::dev_log!(
			"ipc",

			"warn: IPC forward notification degraded: reason='{}' domain='{}' \
			 command='{}' detail='{}' gap_total={} gap_retained={} \
			 gaps_evicted={}",
			ReasonCode,

			Domain,

			Command,

			Detail,

			Snapshot.metrics.total(),

			Snapshot.last_gaps.len(),

			Snapshot.gaps_evicted
		);

		Discard::Ack::Fn(Reason::New("CocoonNotificationDegraded"))
	}

	/// Answer a typed null acknowledgement for an accepted notification
	/// submission.
	pub fn NotificationAccepted() -> Result<Value, String> {
		Discard::Ack::Fn(Reason::New("CocoonNotificationQueued"))
	}
}

/// Feature-gated Cocoon forwarding entry point under `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub mod Forward {
	use serde_json::Value;

	use super::{Classify, Failure};

	/// Forward one IPC command to `cocoon-main`.
	///
	/// Requests return a structured error when Cocoon is disconnected or the
	/// request fails; notifications are submitted to the bounded best-effort
	/// proactor and answer typed null acknowledgements.
	pub async fn Send(
		Domain:&'static str,

		Command:&str,

		Payload:Value,
	) -> Result<Value, String> {
		crate::dev_log!("ipc", "{}: {} (→ Cocoon)", Domain, Command);

		if Classify::IsNotification(Command) {
			let Submitted =
				crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
					"cocoon-main".to_string(),

					Command.to_string(),

					Payload,
				);

			match &Submitted {
				::Reactor::BestEffort::Outcome::Queued { .. }

				| ::Reactor::BestEffort::Outcome::Delivered { .. } => {
					crate::dev_log!(
						"ipc",

						"{}: notification {} accepted by the Cocoon \
						 best-effort proactor",
						Domain,

						Command
					);

					Failure::NotificationAccepted()
				},

				Other => {
					let ReasonCode = match Other.kind() {
						::Reactor::BestEffort::OutcomeKind::Degraded => {
							"CocoonNotificationDegraded"
						},

						::Reactor::BestEffort::OutcomeKind::Dropped => {
							"CocoonNotificationDropped"
						},

						::Reactor::BestEffort::OutcomeKind::Skipped => {
							"CocoonNotificationSkipped"
						},

						_ => "CocoonNotificationFailed",
					};

					Failure::NotificationDegraded(
						Domain,

						Command,

						ReasonCode,

						Other
							.detail()
							.unwrap_or("notification not accepted by proactor"),
					)
				},
			}
		} else if crate::Vine::Client::Connection::IsClientConnected::Fn(
			"cocoon-main",
		) {
			match crate::Vine::Client::Dispatch::SendRequest::Fn(
				"cocoon-main",

				Command.to_string(),

				Payload,

				10_000,
			)
			.await
			{
				Ok(Response) => Ok(Response),

				Err(Error) => {
					let ReasonCode = Failure::ReasonOf(&Error);

					let Detail = Error.to_string();

					Failure::RequestFailed(Domain, Command, ReasonCode, &Detail)
				},
			}
		} else {
			crate::dev_log!(
				"ipc",

				"{}: Cocoon disconnected - returning structured error for \
				 request {}",
				Domain,

				Command
			);

			Failure::RequestFailed(
				Domain,

				Command,

				"CocoonDisconnected",

				"Cocoon sidecar 'cocoon-main' is not connected",
			)
		}
	}
}

/// `NodeDeferred` fallback outcome for commands Cocoon rejected, under
/// `ReactorCoverage`.
#[cfg(feature = "ReactorCoverage")]
pub mod Deferred {
	use std::fmt::Debug;

	use serde_json::Value;

	use Store::Foundation::Discard::{self, Reason::Struct as Reason};

	/// Build the outcome for a deferred command Cocoon rejected.
	///
	/// Requests return a structured error naming `CocoonDeferredRejected`, the
	/// method, route and coverage gap accounting; notifications/events record
	/// an explicit degraded gap and answer a typed degraded null
	/// acknowledgement.
	pub fn Rejected(
		Command:&str,

		Tier:&str,

		Error:&impl Debug,
	) -> Result<Value, String> {
		let Flags = crate::IPC::ReactorCoverage::Shape::Flags::Fn(Command);

		let Gaps = crate::IPC::ReactorCoverage::Gap::Ring::Fn();

		if Flags.is_notification() {
			Gaps.record(
				Command,

				::Reactor::Coverage::Decision::Delegate,

				"CocoonDeferredNotificationDegraded",
			);

			let GapTotal = Gaps.total();

			crate::dev_log!(
				"ipc",

				"warn: [NodeDeferred] notification {} deferred but Cocoon \
				 rejected: {:?} (reason=CocoonDeferredNotificationDegraded, \
				 route=NodeDeferred, tier={}, flags=0x{:X}, gap_total={}) - \
				 returning degraded ack",
				Command,

				Error,

				Tier,

				Flags.bits(),

				GapTotal
			);

			Discard::Ack::Fn(Reason::New("CocoonDeferredNotificationDegraded"))
		} else {
			Gaps.record(
				Command,

				::Reactor::Coverage::Decision::Delegate,

				"CocoonDeferredRejected",
			);

			let GapTotal = Gaps.total();

			let GapCount = Gaps.count(Command);

			crate::dev_log!(
				"ipc",

				"warn: [NodeDeferred] request {} deferred but Cocoon rejected: \
				 {:?} (reason=CocoonDeferredRejected, route=NodeDeferred, \
				 tier={}, flags=0x{:X}, gap_total={}, gap_count={})",
				Command,

				Error,

				Tier,

				Flags.bits(),

				GapTotal,

				GapCount
			);

			Err(format!(
				"IPC deferred request rejected: reason='CocoonDeferredRejected' \
				 method='{}' route='NodeDeferred' tier='{}' flags=0x{:X} \
				 gap_total={} gap_count={} error={:?}",
				Command,

				Tier,

				Flags.bits(),

				GapTotal,

				GapCount,

				Error
			))
		}
	}
}

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use serde_json::{Value, json};

	use crate::IPC::WindServiceHandlers::Shared::Utilities;

	use super::{Accounting, Classify, Failure, Forward};

	#[test]
	fn classifies_requests_and_notifications() {
		assert!(!Classify::IsNotification("file:stat"));

		assert!(!Classify::IsNotification("file:readFile"));

		assert!(!Classify::IsNotification("language:provideHover"));

		assert!(!Classify::IsNotification("scm:createSourceControl"));

		assert!(!Classify::IsNotification("commands:execute"));

		assert!(Classify::IsNotification("telemetry:log"));

		assert!(Classify::IsNotification("logger:log"));

		assert!(Classify::IsNotification("commands:onDidRegisterCommand"));

		assert!(Classify::IsNotification("sky:editor:selectionChanged"));

		assert!(Classify::IsNotification("custom:notifyEvent"));
	}

	#[test]
	fn request_failures_are_structured_errors_with_bounded_gap() {
		let Before = Accounting::Shared().Snapshot();

		let Outcome = Failure::RequestFailed(
			"file",

			"file:readFile",

			"CocoonRequestTimeout",

			"request timed out after 10000ms",
		);

		let Error = Outcome.expect_err("a failed request must be an error");

		assert!(Error.contains("reason='CocoonRequestTimeout'"));

		assert!(Error.contains("domain='file'"));

		assert!(Error.contains("command='file:readFile'"));

		assert!(Error.contains("route='cocoon-main'"));

		assert!(Error.contains("kind=request"));

		assert!(Error.contains("gap_total="));

		assert!(Error.contains("gap_retained="));

		let After = Accounting::Shared().Snapshot();

		assert!(After.request_failures >= Before.request_failures + 1);

		assert!(After.metrics.failed >= Before.metrics.failed + 1);

		assert!(After.last_gaps.len() <= Accounting::GAP_CAPACITY);
	}

	#[test]
	fn notification_degradation_is_a_typed_ack_with_bounded_gap() {
		let Before = Accounting::Shared().Snapshot();

		let Outcome = Failure::NotificationDegraded(
			"telemetry",

			"telemetry:log",

			"CocoonNotificationDegraded",

			"no Tokio runtime; notification not scheduled",
		);

		assert_eq!(Outcome, Ok(Value::Null));

		let After = Accounting::Shared().Snapshot();

		assert!(
			After.notification_degraded >= Before.notification_degraded + 1
		);

		assert!(After.metrics.degraded >= Before.metrics.degraded + 1);

		assert!(After.last_gaps.len() <= Accounting::GAP_CAPACITY);
	}

	#[test]
	fn accepted_notification_is_a_typed_ack() {
		assert_eq!(Failure::NotificationAccepted(), Ok(Value::Null));
	}

	#[test]
	fn local_recorder_bounds_gaps_and_clips_text() {
		let Recorder = Accounting::New();

		let Long = "x".repeat(Accounting::TEXT_LIMIT + 200);

		let Recorded = Accounting::GAP_CAPACITY + 100;

		for Index in 0..Recorded {
			let Command = format!("test:request{}", Index);

			Recorder.RecordRequestFailure(
				"test",

				&Command,

				"CocoonRPCError",

				&Long,
			);
		}

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.request_failures, Recorded as u64);

		assert_eq!(Snapshot.metrics.failed, Recorded as u64);

		assert_eq!(Snapshot.last_gaps.len(), Accounting::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, 100);

		assert_eq!(Snapshot.last_gaps[0].command, "test:request100");

		assert_eq!(
			Snapshot.last_gaps[Accounting::GAP_CAPACITY - 1].command,

			format!("test:request{}", Recorded - 1)
		);

		for Gap in &Snapshot.last_gaps {
			assert_eq!(Gap.kind, Accounting::Kind::Request);

			assert_eq!(Gap.reason, "CocoonRPCError");

			assert_eq!(Gap.domain, "test");

			assert!(
				Gap.detail.len() <= Accounting::TEXT_LIMIT + '…'.len_utf8()
			);

			assert!(Gap.detail.ends_with('…'));
		}

		Recorder.RecordNotificationDegraded(
			"test",

			"telemetry:log",

			"CocoonNotificationDegraded",

			"no Tokio runtime",
		);

		let Snapshot = Recorder.Snapshot();

		assert_eq!(Snapshot.notification_degraded, 1);

		assert_eq!(Snapshot.metrics.degraded, 1);

		assert_eq!(Snapshot.last_gaps.len(), Accounting::GAP_CAPACITY);

		assert_eq!(Snapshot.gaps_evicted, 101);

		assert_eq!(
			Snapshot.last_gaps.last().map(|Gap| Gap.kind),

			Some(Accounting::Kind::Notification)
		);

		assert_eq!(
			Snapshot.last_gaps.last().map(|Gap| Gap.sequence),

			Some((Recorded + 1) as u64)
		);
	}

	#[test]
	fn vine_error_reasons_are_explicit() {
		use Vine::Error::VineError::Enum as VineError;

		assert_eq!(
			Failure::ReasonOf(&VineError::RequestTimeout {
				SideCarIdentifier:"cocoon-main".to_string(),

				MethodName:"file:readFile".to_string(),

				TimeoutMilliseconds:10_000,
			}),

			"CocoonRequestTimeout"
		);

		assert_eq!(
			Failure::ReasonOf(&VineError::RPCError("boom".to_string())),

			"CocoonRPCError"
		);

		assert_eq!(
			Failure::ReasonOf(&VineError::ClientNotConnected(
				"cocoon-main".to_string()
			)),

			"CocoonDisconnected"
		);
	}

	#[tokio::test]
	async fn feature_on_disconnected_request_returns_structured_error() {
		let Before = Accounting::Shared().Snapshot();

		let Command = "file:readFile".to_string();

		let Arguments:Vec<Value> = vec![];

		let Outcome:Result<Value, String> =
			forward_to_cocoon!("file", Command, Arguments);

		let Error = Outcome.expect_err("disconnected request must be an error");

		assert!(Error.contains("reason='CocoonDisconnected'"));

		assert!(Error.contains("domain='file'"));

		assert!(Error.contains("command='file:readFile'"));

		assert!(Error.contains("gap_total="));

		let After = Accounting::Shared().Snapshot();

		assert!(After.request_failures >= Before.request_failures + 1);
	}

	#[tokio::test]
	async fn notification_forward_returns_typed_ack() {
		let Outcome =
			Forward::Send("telemetry", "telemetry:log", json!([{}])).await;

		assert_eq!(Outcome, Ok(Value::Null));
	}
}

#[cfg(all(test, not(feature = "ReactorBestEffort")))]
mod Test {
	use serde_json::Value;

	use Store::Foundation::Discard::{self, Reason::Struct as Reason};

	use crate::{IPC::WindServiceHandlers::Shared::Utilities, dev_log};

	#[tokio::test]
	async fn feature_off_disconnected_request_keeps_null_ack_shape() {
		let Command = "file:readFile".to_string();

		let Arguments:Vec<Value> = vec![];

		let Outcome:Result<Value, String> =
			forward_to_cocoon!("file", Command, Arguments);

		assert_eq!(Outcome, Ok(Value::Null));
	}
}

#[cfg(all(test, feature = "ReactorCoverage"))]
mod DeferredTest {
	use serde_json::Value;

	use super::Deferred;

	#[test]
	fn rejected_deferred_request_is_a_structured_error() {
		let Error = "Cocoon rejected the request".to_string();

		let Outcome = Deferred::Rejected(
			"cocoonforward:requestRejected",

			"NodeDeferred",

			&Error,
		);

		let Text =
			Outcome.expect_err("rejected deferred request must be an error");

		assert!(Text.contains("CocoonDeferredRejected"));

		assert!(Text.contains("cocoonforward:requestRejected"));

		assert!(Text.contains("route='NodeDeferred'"));

		assert!(Text.contains("tier='NodeDeferred'"));

		assert!(Text.contains("gap_total="));

		assert!(Text.contains("gap_count="));
	}

	#[test]
	fn rejected_deferred_notification_is_a_degraded_ack() {
		let Before = crate::IPC::ReactorCoverage::Gap::Ring::Fn().total();

		let Error = "Cocoon rejected the notification".to_string();

		let Outcome = Deferred::Rejected(
			"cocoonforward:onDidRejected",

			"NodeDeferred",

			&Error,
		);

		assert_eq!(Outcome, Ok(Value::Null));

		let After = crate::IPC::ReactorCoverage::Gap::Ring::Fn().total();

		assert!(After >= Before + 1);
	}
}
