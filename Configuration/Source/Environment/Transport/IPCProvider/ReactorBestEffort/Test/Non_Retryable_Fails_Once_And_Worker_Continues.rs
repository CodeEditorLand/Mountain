//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Non_Retryable_Fails_Once_And_Worker_Continues: permanent errors are not retried
//!
//! ## Contract
//!
//! - A permanent error MUST stop after one attempt even with a 4-attempt
//!   policy: `failed == 1`, `retried == 0`, gap `attempts == 1` and the error
//!   detail preserved.
//! - The next job in the same lane MUST still be delivered.
//!
//! ## Limits
//!
//! - Zero backoff keeps the test fast.

#[tokio::test]
async fn Permanent_Failure_Is_Not_Retried_And_Next_Job_Runs() {
	let transport = Arc::new(FakeTransport::new());

	transport.fail_next([FakeError::Permanent("bad method")]);

	let proactor = proactor(&transport, config(8, 8, 4));

	proactor.submit(job("cocoon", "permanent"));

	proactor.submit(job("cocoon", "next"));

	wait_until(|| {
		proactor.metrics().failed.Value() == 1
			&& proactor.metrics().delivered.Value() == 1
	})
	.await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 2);

	assert_eq!(snapshot.failed.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.retried.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.last_gaps.len(), 1);

	let gap = &snapshot.last_gaps[0];

	assert_eq!(gap.kind, GapKind::Failed);

	assert_eq!(gap.method, "permanent");

	assert_eq!(gap.detail, "bad method");

	assert_eq!(gap.attempts, 1);

	assert_eq!(transport.calls(), 2);

	assert_eq!(transport.delivered_methods(), vec!["next"]);
}

use std::sync::Arc;

use super::{
	super::GapKind,
	Support::{FakeError, FakeTransport, config, job, proactor, wait_until},
};
