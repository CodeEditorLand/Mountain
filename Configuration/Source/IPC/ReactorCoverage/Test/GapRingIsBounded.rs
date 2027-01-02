//! # LibraryMountain::IPC::ReactorCoverage::Test::GapRingIsBounded: bounded gap registry and structured error
//!
//! ## Contract
//!
//! - `Gap::Capacity::Const` MUST be 128 and `Gap::Ring::Fn()` MUST return the
//!   same bounded ring on every call.
//! - Recording many unique methods MUST keep `len() <= capacity()` while the
//!   cumulative total counts every record and evicted methods lose their
//!   per-method count.
//! - A fresh `GapRing` MUST bound distinct methods, count repeats and count
//!   evictions.
//! - `Dispatch::Unavailable::Fn` MUST record a gap and return an error naming
//!   the method, route, reason, channel, claim, generated gap, priority and gap
//!   total.
//!
//! ## Limits
//!
//! - Uses the process-wide ring; assertions on the shared total are monotonic
//!   so parallel tests cannot make them flaky.

use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::GapRing::GapRing;

use crate::IPC::ReactorCoverage::{Dispatch, Gap, Plan, Shape};

#[test]
fn Fn() {
	assert_eq!(Gap::Capacity::Const, 128);

	let ring = Gap::Ring::Fn();

	assert_eq!(ring.capacity(), 128);

	assert!(std::ptr::eq(ring, Gap::Ring::Fn()));

	let before = ring.total();

	for index in 0..300 {
		ring.record(
			&format!("coverage-test:unknown{}", index),
			Decision::Unavailable,
			"coverage-test",
		);
	}

	assert!(ring.total() >= before + 300);

	assert_eq!(ring.len(), 128);

	assert!(ring.len() <= ring.capacity());

	assert!(ring.entries().len() <= 128);

	// Oldest entries were evicted; the newest entry is retained.
	assert_eq!(ring.count("coverage-test:unknown0"), 0);

	assert_eq!(ring.count("coverage-test:unknown299"), 1);

	// Fresh small ring: bounded, counts repeats, counts evictions.
	let small = GapRing::new(2);

	assert_eq!(small.record("a", Decision::Unavailable, "r"), 1);

	assert_eq!(small.record("a", Decision::Unavailable, "r"), 2);

	assert_eq!(small.record("b", Decision::Unavailable, "r"), 1);

	assert_eq!(small.record("c", Decision::Unavailable, "r"), 1);

	assert_eq!(small.len(), 2);

	assert_eq!(small.total(), 4);

	assert_eq!(small.evicted(), 1);

	assert_eq!(small.count("a"), 0);

	assert_eq!(small.count("b"), 1);

	assert_eq!(small.count("c"), 1);

	assert_eq!(small.entries().len(), 2);

	// Unavailable dispatch records a gap and returns a structured error.
	let command = "coverage-test:unavailable-dispatch";

	let flags = Shape::Flags::Fn(command);

	let classification = Plan::Current::Fn().classify(command, flags);

	assert!(classification.is_unavailable());

	let before = Gap::Ring::Fn().total();

	let outcome = Dispatch::Unavailable::Fn(command, &classification, flags);

	let text = outcome.expect_err("unavailable must return an error");

	assert!(text.contains("IPC coverage unavailable"));

	assert!(text.contains(command));

	assert!(text.contains("route=Unavailable"));

	assert!(text.contains("requested="));

	assert!(text.contains("fell_back="));

	assert!(text.contains("reason="));

	assert!(text.contains("confidence="));

	assert!(text.contains("channel="));

	assert!(text.contains("claim="));

	assert!(text.contains("generated_gap="));

	assert!(text.contains("priority="));

	assert!(text.contains("gap_total="));

	assert!(Gap::Ring::Fn().total() > before);

	assert_eq!(Gap::Ring::Fn().count(command), 1);
}