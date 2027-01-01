//! # LibraryMountain::IPC::ReactorObservation::Test::BoundedState: bounded ledgers, failure rings and gap rings
//!
//! ## Contract
//!
//! - `FailureRing::new(64)` retains at most 64 records oldest-first, evicts the
//!   oldest on overflow, counts evictions and keeps `dropped` cumulative across
//!   `clear()`.
//! - Recording 300 unique commands keeps the routing ledger at or below 256
//!   retained surfaces and evicts the oldest.
//! - Recording 100 unique failing commands keeps the failure ring at or below
//!   64 entries and the failure gap ring at or below 64 distinct commands.
//!
//! ## Limits
//!
//! - The process-wide checks are serialized with the other module tests and use
//!   monotonic or bounded assertions.

use super::Serial;

use crate::IPC::ReactorObservation::{
	Failure::Failure,
	FailureRing::FailureRing,
	Record,
	Snapshot,
};

#[test]
fn FailureRingEvictsOldest() {

	let Ring = FailureRing::new(64);

	assert_eq!(Ring.capacity(), 64);

	assert!(Ring.is_empty());

	for Index in 0..100usize {
		Ring.push(Failure::New(
			format!("ReactorObservationTest:ring-{Index}"),

			"NativeIPCFailed",

			Index,
		));
	}

	assert_eq!(Ring.len(), 64);

	assert!(Ring.len() <= Ring.capacity());

	assert_eq!(Ring.dropped(), 36);

	let Entries = Ring.entries();

	assert_eq!(Entries.len(), 64);

	assert_eq!(
		Entries.first().expect("oldest retained").command,

		"ReactorObservationTest:ring-36"
	);

	assert_eq!(
		Entries.last().expect("newest retained").command,

		"ReactorObservationTest:ring-99"
	);

	assert_eq!(Entries.last().expect("newest retained").error_bytes, 99);

	assert!(
		Entries
			.iter()
			.all(|Entry| Entry.command != "ReactorObservationTest:ring-0")
	);

	Ring.clear();

	assert!(Ring.is_empty());

	// `dropped` stays cumulative across clear.
	assert_eq!(Ring.dropped(), 36);
}

#[test]
fn LedgerSurfacesAreBounded() {

	let _Guard = Serial();

	let Before = Snapshot::Fn();

	for Index in 0..300usize {
		Record::Invoke(
			&format!("ReactorObservationTest:bounded-{Index}"),

			true,

			None,
		);
	}

	let After = Snapshot::Fn();

	assert!(
		After.endpoints.len() <= 256,

		"retained {} surfaces",

		After.endpoints.len()
	);

	assert!(
		After.evicted >= Before.evicted + 44,

		"evicted before={} after={}",

		Before.evicted,

		After.evicted
	);

	assert!(
		After
			.endpoints
			.iter()
			.any(|(Name, _)| Name == "ReactorObservationTest:bounded-299")
	);

	assert!(
		!After
			.endpoints
			.iter()
			.any(|(Name, _)| Name == "ReactorObservationTest:bounded-0")
	);
}

#[test]
fn FailureGapRingIsBounded() {

	let _Guard = Serial();

	let Before = Snapshot::Fn();

	for Index in 0..100usize {
		Record::Invoke(
			&format!("ReactorObservationTest:gap-failure-{Index}"),

			false,

			Some("boom"),
		);
	}

	let After = Snapshot::Fn();

	assert_eq!(After.failure_gaps, Before.failure_gaps + 100);

	assert!(
		After.failure_evicted >= Before.failure_evicted + 36,

		"failure evicted before={} after={}",

		Before.failure_evicted,

		After.failure_evicted
	);

	assert!(After.failures.len() <= 64);

	assert_eq!(
		After.failures.last().expect("newest failure retained").command,

		"ReactorObservationTest:gap-failure-99"
	);

	assert!(After.failures.iter().all(|Entry| {
		Entry.command != "ReactorObservationTest:gap-failure-0"
	}));
}
