//! # LibraryMountain::IPC::ReactorObservation::Test::DiagnosticsReport: diagnostics aggregate
//!
//! ## Contract
//!
//! - `Diagnostics::Snapshot()` exposes the recorded native notification and the
//!   bounded surface and failure lists.
//! - Its failure gap total agrees with `Snapshot::Fn()` when no other
//!   observation happens in between.
//!
//! ## Limits
//!
//! - Serialized with the other module tests; only this module touches the
//!   native failure gap ring.

use super::Serial;

use crate::IPC::ReactorObservation::{Diagnostics, Record, Snapshot};

#[test]
fn Fn() {

	let _Guard = Serial();

	let Command = "ReactorObservationTest:diagnostics-notification";

	Record::Notification(Command, true);

	let Report = Diagnostics::Snapshot();

	assert!(Report.notifications >= 1);

	assert!(Report.endpoints.len() <= 256);

	assert!(Report.failures.len() <= 64);

	assert!(Report.endpoints.iter().any(|(Name, _)| Name == Command));

	assert_eq!(Report.failure_gaps, Snapshot::Fn().failure_gaps);

	assert_eq!(Report.failure_evicted, Snapshot::Fn().failure_evicted);
}
