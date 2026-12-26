//! # LibraryMountain::IPC::ReactorObservation::Test::SpanLabelsForOutcome: per-call span labels
//!
//! ## Contract
//!
//! - `Record::SpanLabelsForOutcome(command, succeeded, None)` projects the
//!   labels the wrapper's `Record::Invoke` is about to record for a native arm:
//!   `ipc.command` plus `ipc.route`, `ipc.fidelity`, `ipc.result` and
//!   `ipc.implementation`, without recording an observation.
//! - A failed native outcome projects `ipc.result = Failed`, and the error text
//!   is never carried into any label.
//! - When the coverage fallback recorded this call, its attributes carried on
//!   the per-invocation token produce the same labels as the recorded
//!   observation, before the wrapper's `Record::Invoke` runs.
//! - Projecting labels does not change observation counters or retained
//!   attributes, and `Record::SpanLabels` for an unknown command yields only
//!   `ipc.command`.
//!
//! ## Limits
//!
//! - Serialized with the other module tests; uses unique synthetic commands.

#[cfg(feature = "ReactorCoverage")]
use Reactor::Routing::{Fidelity, ResultKind, Route};

use super::Serial;
use crate::IPC::ReactorObservation::{Invocation, Record, Snapshot};

#[test]
fn NativeProjectionMatchesRecordedObservation() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:span-labels-native";

	let Before = Snapshot::Attributes();

	// Before the wrapper's `Record::Invoke`, nothing is retained for this
	// fresh command, yet the projected labels already describe the native
	// observation that is about to be recorded.
	assert!(Record::SpanAttributes(Command).is_none());

	let Projected = Record::SpanLabelsForOutcome(Command, true, None);

	assert_eq!(Projected.len(), 5);

	assert_eq!(Projected[0], ("ipc.command", Command));

	assert!(Projected.contains(&("ipc.route", "Native")));

	assert!(Projected.contains(&("ipc.fidelity", "Unverified")));

	assert!(Projected.contains(&("ipc.result", "Delivered")));

	#[cfg(feature = "ReactorParity")]
	assert!(Projected.contains(&("ipc.implementation", "coverage:native")));

	#[cfg(not(feature = "ReactorParity"))]
	assert!(Projected.contains(&("ipc.implementation", "native:ipc")));

	// Projection alone records nothing and changes no counter.
	let AfterProjection = Snapshot::Attributes();

	assert_eq!(AfterProjection.total, Before.total);

	assert!(Record::SpanAttributes(Command).is_none());

	// The wrapper then records the native observation exactly once.
	Record::Invoke(Command, true, None);

	let AfterRecord = Snapshot::Attributes();

	assert_eq!(AfterRecord.total, Before.total + 1);

	let Recorded = Record::SpanLabels(Command);

	assert_eq!(Recorded.len(), 5);

	assert_eq!(Projected, Recorded);
}

#[test]
fn ProjectionDoesNotOverwriteRetainedObservation() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:span-labels-projection-pure";

	Record::Invoke(Command, true, None);

	let Before = Snapshot::Attributes();

	let RetainedBefore =
		Record::SpanAttributes(Command).expect("attributes retained");

	let Projected = Record::SpanLabelsForOutcome(Command, false, None);

	assert!(Projected.contains(&("ipc.result", "Failed")));

	assert_eq!(Snapshot::Attributes(), Before);

	assert_eq!(Record::SpanAttributes(Command), Some(RetainedBefore));

	assert!(Record::SpanLabels(Command).contains(&("ipc.result", "Delivered")));
}

#[test]
fn FailureProjectionCarriesNoSecretText() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:span-labels-failure";

	let Secret = "secret token=abc123";

	let Projected = Record::SpanLabelsForOutcome(Command, false, None);

	assert_eq!(Projected.len(), 5);

	assert_eq!(Projected[0], ("ipc.command", Command));

	assert!(Projected.contains(&("ipc.route", "Native")));

	assert!(Projected.contains(&("ipc.result", "Failed")));

	assert!(Projected.iter().all(|(Key, Value)| {
		!Key.contains("secret")
			&& !Value.contains("secret")
			&& !Value.contains("abc123")
	}));

	Record::Invoke(Command, false, Some(Secret));

	let Recorded = Record::SpanLabels(Command);

	assert_eq!(Projected, Recorded);

	let Debug = format!("{:?}", Recorded);

	assert!(!Debug.contains("secret"));

	assert!(!Debug.contains("abc123"));
}

#[test]
fn UnknownCommandHasOnlyCommandLabel() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:span-labels-unknown";

	assert!(Record::SpanAttributes(Command).is_none());

	assert_eq!(Record::SpanLabels(Command), vec![("ipc.command", Command)]);
}

#[test]
fn NativeTokenCarriesNoFallbackAttributes() {
	let Token = Invocation::Token::New(
		"ReactorObservationTest:span-labels-native-token",
	);

	assert!(Token.ObservedAttributes().is_none());

	assert!(!Token.Handled());
}

#[cfg(feature = "ReactorCoverage")]
#[tokio::test]
async fn FallbackLabelsMatchRecordedObservation() {
	use Reactor::Coverage::Decision;

	let _Guard = Serial();

	let Command = "ReactorObservationTest:span-labels-fallback";

	let Before = Snapshot::Attributes();

	let Token = Invocation::Token::New(Command);

	let DispatchToken = Token.clone();

	let OwnedCommand = Command.to_string();

	let Dispatched = tokio::spawn(async move {
		Invocation::Scope::Fn(DispatchToken, async move {
			Record::Fallback(&OwnedCommand, Decision::DiscardAck, false, true);

			Invocation::Mark(&OwnedCommand);
		})
		.await;
	})
	.await;

	assert!(Dispatched.is_ok(), "fallback dispatch simulation must not panic");

	Invocation::Publish(&Token);

	// At span emission time the wrapper's `Record::Invoke` has not run yet:
	// the attributes carried on this invocation's own token are the
	// fallback's recorded observation, not another call's latest entry.
	let Observed = Token
		.ObservedAttributes()
		.expect("fallback attributes carried on token");

	assert_eq!(Observed.route, Route::DiscardAck);

	assert_eq!(Observed.fidelity, Fidelity::Degraded);

	assert_eq!(Observed.result, ResultKind::Degraded);

	assert_eq!(Observed.implementation, "coverage:discard");

	let Projected = Record::SpanLabelsForOutcome(Command, true, Some(Observed));

	assert_eq!(Projected.len(), 5);

	assert_eq!(Projected[0], ("ipc.command", Command));

	assert!(Projected.contains(&("ipc.route", "DiscardAck")));

	assert!(Projected.contains(&("ipc.fidelity", "Degraded")));

	assert!(Projected.contains(&("ipc.result", "Degraded")));

	assert!(Projected.contains(&("ipc.implementation", "coverage:discard")));

	let Recorded = Record::SpanLabels(Command);

	assert_eq!(Projected, Recorded);

	// The wrapper consumes the receipt and records nothing; the span labels
	// still equal the fallback's single recorded observation.
	let After = Snapshot::Attributes();

	assert_eq!(After.total, Before.total + 1);

	Record::Invoke(Command, true, None);

	assert_eq!(Snapshot::Attributes().total, After.total);

	assert_eq!(Record::SpanLabels(Command), Projected);
}
