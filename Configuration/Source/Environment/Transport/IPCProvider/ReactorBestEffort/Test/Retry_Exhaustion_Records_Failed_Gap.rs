//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Retry_Exhaustion_Records_Failed_Gap: exhaustion records a Failed gap and the worker continues
//!
//! ## Contract
//!
//! - With a 2-attempt policy, two scripted transient failures for one job MUST
//!   exhaust it: `failed == 1`, `retried == 1`, one `Failed` gap with the last
//!   error detail and `attempts == 2`.
//! - The following queued job MUST still be delivered by the same worker.
//!
//! ## Limits
//!
//! - Zero backoff keeps the test fast.

use std::sync::Arc;

use super::{
	super::GapKind,
	Support::{FakeError, FakeTransport, config, job, proactor, wait_until},
};

#[tokio::test]
async fn Exhausted_Retries_Record_Failed_Gap_And_Continue() {
	let transport = Arc::new(FakeTransport::new());

	transport
		.fail_next([FakeError::Transient("t1"), FakeError::Transient("t2")]);

	let proactor = proactor(&transport, config(8, 8, 2));

	proactor.submit(job("cocoon", "doomed"));

	proactor.submit(job("cocoon", "after"));

	wait_until(|| {
		proactor.metrics().delivered.Value() == 1
			&& proactor.metrics().failed.Value() == 1
	})
	.await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 2);

	assert_eq!(snapshot.failed.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.retried.Value(), 1);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.last_gaps.len(), 1);

	let gap = &snapshot.last_gaps[0];

	assert_eq!(gap.kind, GapKind::Failed);

	assert_eq!(gap.sidecar, "cocoon");

	assert_eq!(gap.method, "doomed");

	assert_eq!(gap.detail, "t2");

	assert_eq!(gap.attempts, 2);

	assert_eq!(gap.sequence, 1);

	assert_eq!(transport.delivered_methods(), vec!["after"]);

	assert_eq!(transport.calls(), 3);
}

#[tokio::test]
async fn Exhaustion_Of_One_Sidecar_Does_Not_Block_Another() {
	let transport = Arc::new(FakeTransport::new());

	transport.fail_next([
		FakeError::Transient("down-1"),
		FakeError::Transient("down-2"),
	]);

	let proactor = proactor(&transport, config(8, 8, 2));

	proactor.submit(job("alpha", "doomed"));

	proactor.submit(job("beta", "healthy"));

	wait_until(|| {
		proactor.metrics().failed.Value() == 1
			&& proactor.metrics().delivered.Value() == 1
	})
	.await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.failed.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.last_gaps.len(), 1);

	assert_eq!(snapshot.last_gaps[0].sidecar, "alpha");

	assert_eq!(transport.delivered_methods(), vec!["healthy"]);
}
