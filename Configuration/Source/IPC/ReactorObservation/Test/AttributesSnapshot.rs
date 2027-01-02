//! # LibraryMountain::IPC::ReactorObservation::Test::AttributesSnapshot: structured attributes for OTel parity
//!
//! ## Contract
//!
//! - `Record::SpanAttributes(command)` returns the latest route, fidelity,
//!   result, static implementation id and notification flag for a command.
//! - `SpanAttributes::Labels()` yields the four static OTel-ready pairs and
//!   `IsParity()` reflects the recorded fidelity.
//! - The attributes snapshot is bounded to 256 commands, counts evictions and
//!   cumulative observations, keeps the newest commands and never retains raw
//!   error text or arguments.
//!
//! ## Limits
//!
//! - Serialized with the other module tests; uses unique synthetic commands.

use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;

use super::Serial;
use crate::IPC::ReactorObservation::{Record, Snapshot};

#[test]
fn Fn() {
	let _Guard = Serial();

	let Before = Snapshot::Attributes();

	let Command = "ReactorObservationTest:attributes-native";

	Record::Invoke(Command, true, None);

	let After = Snapshot::Attributes();

	assert_eq!(After.total, Before.total + 1);

	assert!(After.capacity > 0);

	let Attributes =
		Record::SpanAttributes(Command).expect("attributes retained");

	assert_eq!(Attributes.route, Route::Native);

	assert_eq!(Attributes.result, ResultKind::Delivered);

	assert!(!Attributes.notification);

	#[cfg(feature = "ReactorParity")]
	assert_eq!(Attributes.implementation, "coverage:native");

	#[cfg(not(feature = "ReactorParity"))]
	assert_eq!(Attributes.implementation, "native:ipc");

	let Labels = Attributes.Labels();

	assert!(Labels.contains(&("ipc.route", "Native")));

	assert!(Labels.contains(&("ipc.result", "Delivered")));

	assert!(
		Labels.contains(&("ipc.implementation", Attributes.implementation))
	);

	let Span_Labels = Record::SpanLabels(Command);

	// The span carries the command label plus every static attribute pair.
	assert_eq!(Span_Labels.len(), Attributes.Labels().len() + 1);

	assert_eq!(Span_Labels[0], ("ipc.command", Command));

	assert!(Span_Labels.contains(&("ipc.route", "Native")));

	assert!(Span_Labels.contains(&("ipc.result", "Delivered")));

	assert!(
		Span_Labels
			.contains(&("ipc.implementation", Attributes.implementation))
	);

	assert_eq!(
		Record::SpanLabels("ReactorObservationTest:attributes-unknown"),
		vec![("ipc.command", "ReactorObservationTest:attributes-unknown")]
	);

	// A failure with a secret-bearing error keeps only metadata.
	let FailedCommand = "ReactorObservationTest:attributes-failure";

	Record::Invoke(FailedCommand, false, Some("secret token=abc123"));

	let Failed = Record::SpanAttributes(FailedCommand)
		.expect("failure attributes retained");

	assert_eq!(Failed.result, ResultKind::Failed);

	let Debug = format!("{:?}", Failed);

	assert!(!Debug.contains("secret"));

	assert!(!Debug.contains("abc123"));

	let SnapshotDebug = format!("{:?}", Snapshot::Attributes());

	assert!(!SnapshotDebug.contains("secret"));

	assert!(!SnapshotDebug.contains("abc123"));
}

#[test]
fn SnapshotIsBounded() {
	let _Guard = Serial();

	let Before = Snapshot::Attributes();

	for Index in 0..300usize {
		Record::Invoke(
			&format!("ReactorObservationTest:attributes-bounded-{Index}"),
			true,
			None,
		);
	}

	let After = Snapshot::Attributes();

	assert_eq!(After.total, Before.total + 300);

	assert!(After.capacity > 0);

	assert!(After.entries.len() <= After.capacity);

	// The snapshot retains at most `capacity` entries, so every observation
	// beyond the retained set is accounted as evicted.
	assert!(
		After.evicted
			>= Before.evicted + 300usize.saturating_sub(After.capacity),
		"evicted before={} after={} capacity={}",
		Before.evicted,
		After.evicted,
		After.capacity
	);

	assert!(After.entries.iter().any(|(Name, _)| {
		Name == "ReactorObservationTest:attributes-bounded-299"
	}));

	assert!(!After.entries.iter().any(|(Name, _)| {
		Name == "ReactorObservationTest:attributes-bounded-0"
	}));

	assert!(
		Record::SpanAttributes("ReactorObservationTest:attributes-bounded-299")
			.is_some()
	);

	assert!(
		Record::SpanAttributes("ReactorObservationTest:attributes-bounded-0")
			.is_none()
	);
}