//! # LibraryMountain::IPC::ReactorObservation::Test::UnlistedCommand: commands outside the parity catalog
//!
//! ## Contract
//!
//! - A synthetic command absent from the parity catalog is still recorded as
//!   one delivered observation with `Fidelity::Unverified`, both in the shared
//!   `Runtime` ledger and in the local fallback ledger.
//!
//! ## Limits
//!
//! - Uses a unique synthetic surface name so parallel tests cannot collide.

#[test]
fn Fn() {
	let _Guard = Serial();

	let Command = "ReactorObservationTest:unlisted-command";

	Record::Invoke(Command, true, None);

	let Report = Snapshot::Fn();

	let (_, Stats) = Report
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Command)
		.expect("unlisted command recorded");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.delivered, 1);

	assert_eq!(Stats.failed, 0);

	assert_eq!(Stats.gaps, 0);

	assert_eq!(Stats.best_fidelity, Fidelity::Unverified);
}

use Reactor::Routing::Fidelity::Fidelity;

use super::Serial;
use crate::IPC::ReactorObservation::{Record, Snapshot};
