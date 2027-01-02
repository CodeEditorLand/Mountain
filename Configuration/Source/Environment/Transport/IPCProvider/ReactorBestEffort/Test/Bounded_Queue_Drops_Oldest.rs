//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Bounded_Queue_Drops_Oldest: overflow evicts the oldest job in the same lane
//!
//! ## Contract
//!
//! - Submitting `capacity + 3` jobs to one sidecar before the worker runs MUST
//!   retain only the newest `capacity`, count three drops, record three
//!   `Dropped` gaps in eviction order with monotonic sequences, and then
//!   deliver the retained jobs in FIFO order.
//! - Overflow in one sidecar lane MUST NOT drop jobs in another sidecar lane.
//!
//! ## Limits
//!
//! - Relies on the current-thread Tokio test runtime not polling the spawned
//!   worker until the test first yields.

use std::sync::Arc;

use ::Hosted::Execution::BestEffort::Outcome::Outcome;

use super::{
	super::GapKind,
	Support::{FakeTransport, config, job, proactor, wait_until},
};

#[tokio::test]
async fn Overflow_Evicts_Oldest_And_Counts_Dropped() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(4, 8, 2));

	for index in 0..7 {
		assert_eq!(
			proactor.submit(job("cocoon", &format!("method-{index}"))),
			Outcome::queued(())
		);
	}

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 7);

	assert_eq!(snapshot.dropped.Value(), 3);

	assert_eq!(snapshot.pending.Value(), 4);

	assert_eq!(snapshot.delivered.Value(), 0);

	assert_eq!(snapshot.last_gaps.len(), 3);

	assert!(snapshot.last_gaps.iter().all(|gap| gap.kind == GapKind::Dropped));

	assert_eq!(
		snapshot
			.last_gaps
			.iter()
			.map(|gap| gap.method.as_str())
			.collect::<Vec<_>>(),
		vec!["method-0", "method-1", "method-2"]
	);

	assert_eq!(
		snapshot.last_gaps.iter().map(|gap| gap.sequence).collect::<Vec<_>>(),
		vec![1, 2, 3]
	);

	assert!(
		snapshot
			.last_gaps
			.iter()
			.all(|gap| gap.attempts == 0 && gap.sidecar == "cocoon")
	);

	wait_until(|| proactor.metrics().delivered.Value() == 4).await;

	assert_eq!(
		transport.delivered_methods(),
		vec!["method-3", "method-4", "method-5", "method-6"]
	);

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.dropped.Value(), 3);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(snapshot.gaps_evicted.Value(), 0);

	assert_eq!(snapshot.delivered.Value(), 4);
}

#[tokio::test]
async fn Overflow_Is_Per_Sidecar_Lane() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(2, 8, 1));

	for index in 0..3 {
		proactor.submit(job("alpha", &format!("a-{index}")));
	}

	for index in 0..2 {
		proactor.submit(job("beta", &format!("b-{index}")));
	}

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 5);

	assert_eq!(snapshot.dropped.Value(), 1);

	assert_eq!(snapshot.pending.Value(), 4);

	assert_eq!(snapshot.last_gaps.len(), 1);

	assert_eq!(snapshot.last_gaps[0].sidecar, "alpha");

	assert_eq!(snapshot.last_gaps[0].method, "a-0");

	wait_until(|| proactor.metrics().delivered.Value() == 4).await;

	let delivered = transport.delivered.lock().unwrap();

	let alpha: Vec<String> = delivered
		.iter()
		.filter(|job| job.sidecar == "alpha")
		.map(|job| job.method.clone())
		.collect();

	let beta: Vec<String> = delivered
		.iter()
		.filter(|job| job.sidecar == "beta")
		.map(|job| job.method.clone())
		.collect();

	assert_eq!(alpha, vec!["a-1", "a-2"]);

	assert_eq!(beta, vec!["b-0", "b-1"]);
}
