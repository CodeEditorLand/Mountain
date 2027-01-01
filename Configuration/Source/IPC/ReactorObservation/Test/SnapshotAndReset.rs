//! # LibraryMountain::IPC::ReactorObservation::Test::SnapshotAndReset: reset clears module-local state
//!
//! ## Contract
//!
//! - `Reset::Fn()` clears the notification counter, failure gap ring counters
//!   and retained failures.
//! - Without `ReactorParity` it also replaces the local ledger, so `total`,
//!   `delivered`, `failed`, `evicted` and `surfaces` are empty afterwards.
//! - With `ReactorParity` the shared `Runtime` ledger is not cleared by this
//!   module; recording after reset still works in both modes.
//!
//! ## Limits
//!
//! - Serialized with the other module tests; other modules never call this
//!   module's `Reset`.

use super::Serial;

use crate::IPC::ReactorObservation::{Record, Reset, Snapshot};

#[test]
fn Fn() {

	let _Guard = Serial();

	Record::Notification("ReactorObservationTest:reset-notification", true);

	Record::Invoke(
		"ReactorObservationTest:reset-failure",

		false,

		Some("error text"),
	);

	let Before = Snapshot::Fn();

	assert!(Before.notifications >= 1);

	assert!(!Before.failures.is_empty());

	Reset::Fn();

	let After = Snapshot::Fn();

	let AttributesAfter = Snapshot::Attributes();

	assert_eq!(AttributesAfter.total, 0);

	assert!(AttributesAfter.entries.is_empty());

	assert_eq!(After.notifications, 0);

	assert_eq!(After.failure_gaps, 0);

	assert_eq!(After.failure_evicted, 0);

	assert!(After.failures.is_empty());

	#[cfg(not(feature = "ReactorParity"))]
	{
		assert_eq!(After.total, 0);

		assert_eq!(After.delivered, 0);

		assert_eq!(After.failed, 0);

		assert_eq!(After.gaps, 0);

		assert_eq!(After.evicted, 0);

		assert!(After.endpoints.is_empty());
	}

	Record::Invoke("ReactorObservationTest:after-reset", true, None);

	let Reopened = Snapshot::Fn();

	assert!(
		Reopened
			.endpoints
			.iter()
			.any(|(Name, _)| Name == "ReactorObservationTest:after-reset")
	);

	assert!(Reopened.total >= 1);
}
