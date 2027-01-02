//! # LibraryMountain::IPC::ReactorObservation::Record: observation entry points
//!
//! ## Contract
//!
//! - `Invoke(command, succeeded, error)` records one invocation outcome for a
//!   command that matched a native dispatch arm (or reached the existing
//!   non-coverage fallback). `command` is classified as a notification through
//!   `IPC::Notification::Fn` so event-like invocations are counted as notifications;
//!   `error` is used only for its byte length on failure and is never stored.
//! - `Invoke` first asks `Invocation::Consume(command)` whether the
//!   `ReactorCoverage` fallback already recorded this invocation under its own
//!   route. When a receipt exists for the current task and command, `Invoke`
//!   records nothing and returns, so every IPC call is recorded exactly once:
//!   native arms as `Route::Native`, fallback-handled calls under the fallback
//!   decision. No native-arm observation is lost because only invocations the
//!   fallback actually handled publish a receipt.
//! - `Notification(command, succeeded)` records one explicit notification
//!   outcome (the envelope receive path), always counting it as a notification.
//! - `Fallback(command, decision, notification, succeeded)` records one outcome
//!   for a command the coverage fallback actually handled: the route and
//!   fidelity come from `decision` and the parity catalog, the result category
//!   mirrors `ReactorParity::Runtime::Observe` (`Unavailable` -> gap,
//!   `DiscardAck` and fire-and-forget `Delegate` -> degraded, errors ->
//!   failed), and native failure rings are not written.
//! - `FallbackOpen(command, decision)` records one structured gap for a
//!   circuit-open non-native coverage route.
//! - `SpanAttributes(command)` returns the latest structured attributes (route,
//!   fidelity, result, static implementation id, notification flag) retained
//!   for `command` in the bounded attributes table, or `None` when the command
//!   is not retained. Arguments, payloads, error text and secrets are never
//!   stored.
//! - `SpanLabels(command)` returns the OTel-ready attribute list for a span:
//!   always `ipc.command` followed by the latest observation's `ipc.route`,
//!   `ipc.fidelity`, `ipc.result` and `ipc.implementation` pairs when the
//!   command is retained. It borrows `command` for the `ipc.command` value and
//!   never allocates payload-derived data.
//! - `SpanLabelsForOutcome(command, succeeded, observed_fallback)` returns the
//!   OTel-ready attribute list for the invocation that is finishing now, before
//!   the wrapper's `Record::Invoke` runs. When `observed_fallback` is `Some`,
//!   it carries the attributes the coverage fallback recorded for this call on
//!   its per-invocation token; when it is `None`, the labels are the native
//!   labels `Record::Invoke` is about to record for `succeeded` (same
//!   classification, route, catalog fidelity, result and implementation as
//!   `State::Observe`). It never records an observation, consumes a receipt,
//!   mutates counters or allocates payload-derived data.
//! - `Discard(command, reason)` records one explicit, intentional discard (for
//!   example a Shim swallow-rule telemetry drop) in the bounded discard gap
//!   ring with the clipped command and static rule reason; arguments and
//!   payloads are never inspected or stored and the caller's ack is unchanged.
//! - None of these functions panics, allocates unbounded memory, or changes the
//!   caller's `Result` or acknowledgement.
//!
//! ## Limits
//!
//! - Fire-and-forget observations: the outcome is whatever the caller passes;
//!   nothing is retried or re-dispatched.
//! - Error text is not retained; see `Failure`.
//! - `Fallback` and `FallbackOpen` exist only with `ReactorCoverage`;
//!   `FallbackOpen` additionally requires `ReactorParity`.
//! - `SpanLabels` reads the process-wide latest observation per command, which
//!   may belong to an earlier or concurrent call of the same command.
//!   `SpanLabelsForOutcome` describes the current call instead and does not
//!   record it.

use super::{
	Attributes,
	Classify,
	Invocation,
	SpanAttributes::SpanAttributes as ObservationAttributes,
	State,
};

/// Record the outcome of one native invocation.
pub fn Invoke(command: &str, succeeded: bool, error: Option<&str>) {
	// The coverage fallback recorded this invocation once under its own route
	// and published a receipt on this task; do not add a native observation.
	if Invocation::Consume(command) {
		return;
	}

	State::Observe(command, crate::IPC::Notification::Fn(command), succeeded, error);
}

/// Record the outcome of one native notification or event delivery.
pub fn Notification(command: &str, succeeded: bool) {
	State::Observe(command, true, succeeded, None);
}

/// Record the outcome of one invocation the coverage fallback handled.
#[cfg(feature = "ReactorCoverage")]
pub fn Fallback(
	command: &str,

	decision: Reactor::Coverage::Decision::Decision,

	notification: bool,

	succeeded: bool,
) {
	State::ObserveFallback(command, decision, notification, succeeded);
}

/// Record one structured gap for a circuit-open non-native coverage route.
#[cfg(all(feature = "ReactorCoverage", feature = "ReactorParity"))]
pub fn FallbackOpen(command: &str, decision: Reactor::Coverage::Decision::Decision) {
	State::ObserveFallbackOpen(command, decision);
}

/// Latest structured observation attributes retained for `command`, if any.
pub fn SpanAttributes(command: &str) -> Option<ObservationAttributes> {
	Attributes::Lookup(command)
}

/// OTel-ready span attributes for `command`: `ipc.command` plus the latest
/// retained observation labels when one exists.
pub fn SpanLabels<'a>(command: &'a str) -> Vec<(&'static str, &'a str)> {
	let mut Labels: Vec<(&'static str, &'a str)> = Vec::with_capacity(5);

	Labels.push((
		Common::Generated::TelemetrySchema::OTelAttributes::IPCCommand,
		command,
	));

	if let Some(Attributes) = Attributes::Lookup(command) {
		for (Key, Value) in Attributes.Labels() {
			Labels.push((Key, Value));
		}
	}

	Labels
}

/// OTel-ready span attributes for the IPC invocation that is finishing now.
///
/// The dispatcher emits its OTLP span before the entry wrapper's
/// `Record::Invoke` runs, so the latest retained attributes for `command` still
/// describe the previous invocation. This helper returns the labels for the
/// current invocation without recording an observation, mutating counters,
/// consuming a receipt or allocating payload-derived data:
///
/// - `ObservedFallback` carries the attributes the coverage fallback recorded
///   for this call on its per-invocation token (`Invocation::Remember` /
///   `Token::ObservedAttributes`), or `None` when the call was not handled by
///   the fallback;
/// - when it is `None`, the labels are exactly the ones the wrapper's
///   `Record::Invoke` is about to record for a native arm with outcome
///   `succeeded`: same classification, route, catalog fidelity, result and
///   implementation as `State::Observe`.
///
/// The returned list always starts with `ipc.command`, followed by
/// `ipc.route`, `ipc.fidelity`, `ipc.result` and `ipc.implementation`.
pub fn SpanLabelsForOutcome<'a>(
	command: &'a str,

	succeeded: bool,

	ObservedFallback: Option<ObservationAttributes>,
) -> Vec<(&'static str, &'a str)> {
	let mut Labels: Vec<(&'static str, &'a str)> = Vec::with_capacity(5);

	Labels.push((
		Common::Generated::TelemetrySchema::OTelAttributes::IPCCommand,
		command,
	));

	let Attributes = ObservedFallback.unwrap_or_else(|| {
		State::NativeAttributes(command, crate::IPC::Notification::Fn(command), succeeded)
	});

	for (Key, Value) in Attributes.Labels() {
		Labels.push((Key, Value));
	}

	Labels
}

/// Record one explicit, intentional discard keyed by command and static rule
/// reason.
///
/// Only the clipped command name and the static reason are retained; arguments
/// and payloads are never inspected or stored.
pub fn Discard(command: &str, reason: &'static str) {
	super::Discard::Fn(command, reason);
}