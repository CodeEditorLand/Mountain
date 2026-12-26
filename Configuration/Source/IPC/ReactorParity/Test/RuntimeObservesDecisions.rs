//! # LibraryMountain::IPC::ReactorParity::Test::RuntimeObservesDecisions: health, fidelity and bounded observations

use Reactor::{Coverage::Decision, Routing::Fidelity};

use super::super::Runtime;

#[test]
fn Fn() {

	// Isolate the process-wide delegate circuit from any other test.
	Runtime::Reset(Decision::Delegate);

	assert!(!Runtime::CircuitOpen(Decision::Delegate));

	assert!(!Runtime::CircuitOpen(Decision::Native));

	assert!(!Runtime::CircuitOpen(Decision::Unavailable));

	assert!(!Runtime::CircuitOpen(Decision::DiscardAck));

	let Before = Runtime::Snapshot().total;

	let Surface = "ReactorParityTest/synthetic-delegate";

	// Three failed requests open the delegate circuit for later selections.
	for _ in 0..3 {
		Runtime::Observe(Surface, Decision::Delegate, false, false);
	}

	assert!(Runtime::CircuitOpen(Decision::Delegate));

	// A notification is fire-and-forget: success is degraded, not parity, and
	// it records a success that closes the delegate circuit.
	Runtime::Observe(
		"ReactorParityTest/synthetic-notification",

		Decision::Delegate,

		true,

		true,
	);

	assert!(!Runtime::CircuitOpen(Decision::Delegate));

	// Reopen the circuit and record a structured circuit-open gap.
	for _ in 0..3 {
		Runtime::Observe(Surface, Decision::Delegate, false, false);
	}

	Runtime::ObserveOpen("ReactorParityTest/circuit-open", Decision::Delegate);

	let Report = Runtime::Snapshot();

	assert!(Report.total >= Before + 8);

	let Synthetic = Report
		.surfaces
		.iter()
		.find(|(Name, _)| Name == Surface)
		.expect("synthetic surface retained");

	assert_eq!(Synthetic.1.failed, 6);

	assert_eq!(Synthetic.1.best_fidelity, Fidelity::Unverified);

	let Notification = Report
		.surfaces
		.iter()
		.find(|(Name, _)| Name == "ReactorParityTest/synthetic-notification")
		.expect("notification surface retained");

	assert_eq!(Notification.1.degraded, 1);

	assert_eq!(Notification.1.delivered, 0);

	let Circuit = Report
		.surfaces
		.iter()
		.find(|(Name, _)| Name == "ReactorParityTest/circuit-open")
		.expect("circuit gap surface retained");

	assert_eq!(Circuit.1.gaps, 1);

	// Catalog fidelity is used when a route matches a descriptor candidate.
	Runtime::Observe("file:readFile", Decision::Native, false, true);

	let Report = Runtime::Snapshot();

	let Descriptor = Report
		.surfaces
		.iter()
		.find(|(Name, _)| Name == "file:readFile")
		.expect("descriptor surface retained");

	assert!(Descriptor.1.delivered >= 1);

	assert_eq!(Descriptor.1.best_fidelity, Fidelity::Exact);

	Runtime::Reset(Decision::Delegate);

	assert!(!Runtime::CircuitOpen(Decision::Delegate));
}
