//! # LibraryMountain::IPC::ReactorObservation::Test::Discards: explicit discard visibility
//!
//! ## Contract
//!
//! - `Record::Discard(command, reason)` counts every explicit intentional
//!   discard in `Report::discards` and retains the command, static rule reason
//!   and repeat count in `Report::discard_gaps` oldest-first.
//! - Explicit discards never increment the notification counter, never enter
//!   the failure rings and never retain arguments or payloads.
//! - The discard ring retains at most `Discard::CAPACITY` distinct commands,
//!   evicts the oldest and clips long command names to `Discard::COMMAND_LIMIT`
//!   bytes on a character boundary.
//!
//! ## Limits
//!
//! - Serialized with the other module tests; `Reset::Fn()` clears the
//!   module-local discard ring and counters.

use super::Serial;

use crate::IPC::ReactorObservation::{
	Diagnostics,
	Discard,
	Record,
	Reset,
	Snapshot,
};

#[test]
fn explicit_discards_are_counted_with_command_and_rule_reason() {

	let _Guard = Serial();

	Reset::Fn();

	let Before = Snapshot::Fn();

	assert_eq!(Before.discards, 0);

	assert!(Before.discard_gaps.is_empty());

	Record::Discard("telemetry:log", Discard::SHIM_SWALLOWED_REASON);

	Record::Discard("telemetry:log", Discard::SHIM_SWALLOWED_REASON);

	Record::Discard("telemetry:event", "OtherRule");

	let After = Snapshot::Fn();

	assert_eq!(After.discards, Before.discards + 3);

	assert_eq!(After.discard_gaps.len(), 2);

	assert_eq!(After.discard_gaps[0].method, "telemetry:log");

	assert_eq!(After.discard_gaps[0].reason, Discard::SHIM_SWALLOWED_REASON);

	assert_eq!(After.discard_gaps[0].count, 2);

	assert_eq!(After.discard_gaps[1].method, "telemetry:event");

	assert_eq!(After.discard_gaps[1].reason, "OtherRule");

	assert_eq!(After.discard_gaps[1].count, 1);

	// Intentional discards are not failures and are not notifications.
	assert_eq!(After.failure_gaps, Before.failure_gaps);

	assert_eq!(After.notifications, Before.notifications);

	assert!(After.failures.is_empty());

	assert_eq!(Diagnostics::Snapshot().discards, After.discards);

	assert_eq!(Diagnostics::Snapshot().discard_gaps, After.discard_gaps);
}

#[test]
fn discard_ring_is_bounded_and_clips_commands() {

	let _Guard = Serial();

	Reset::Fn();

	let Recorded = Discard::CAPACITY + 10;

	for Index in 0..Recorded {
		Record::Discard(
			&format!("telemetry:discard-{Index}"),

			Discard::SHIM_SWALLOWED_REASON,
		);
	}

	let After = Snapshot::Fn();

	assert_eq!(After.discards, Recorded as u64);

	assert_eq!(After.discard_gaps.len(), Discard::CAPACITY);

	assert_eq!(After.discard_evicted, 10);

	assert_eq!(After.discard_gaps[0].method, "telemetry:discard-10");

	assert_eq!(
		After.discard_gaps[Discard::CAPACITY - 1].method,

		format!("telemetry:discard-{}", Recorded - 1)
	);

	let Long = format!("telemetry:{}", "x".repeat(Discard::COMMAND_LIMIT * 2));

	Record::Discard(&Long, Discard::SHIM_SWALLOWED_REASON);

	let Clipped = Snapshot::Fn();

	let Newest = Clipped
		.discard_gaps
		.last()
		.expect("newest discard retained after eviction");

	assert!(
		Newest.method.len() <= Discard::COMMAND_LIMIT + '…'.len_utf8(),

		"clipped command length {}",

		Newest.method.len()
	);

	assert!(Newest.method.ends_with('…'));

	assert_eq!(Newest.reason, Discard::SHIM_SWALLOWED_REASON);

	assert_eq!(Clipped.discards, (Recorded + 1) as u64);

	assert_eq!(Clipped.discard_evicted, 11);
}

#[test]
fn reset_clears_discard_accounting() {

	let _Guard = Serial();

	Record::Discard("telemetry:log", Discard::SHIM_SWALLOWED_REASON);

	assert!(Snapshot::Fn().discards >= 1);

	Reset::Fn();

	let After = Snapshot::Fn();

	assert_eq!(After.discards, 0);

	assert_eq!(After.discard_evicted, 0);

	assert!(After.discard_gaps.is_empty());
}
