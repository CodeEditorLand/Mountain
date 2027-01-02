//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Retry_Then_Success: a transient failure is retried and counted
//!
//! ## Contract
//!
//! - One scripted transient failure with a 3-attempt policy MUST be retried,
//!   then delivered on the second attempt: `delivered == 1`, `retried == 1`,
//!   `failed == 0`, no gap, and two `deliver` calls.
//! - A first-attempt success MUST NOT count as retried.
//!
//! ## Limits
//!
//! - Zero backoff keeps the test fast; the fixed backoff sleep itself is
//!   covered by the Reactor `Attempt` suite.

use std::sync::Arc;

use super::Support::{
	FakeError,
	FakeTransport,
	config,
	job,
	proactor,
	wait_until,
};

#[tokio::test]
async fn Transient_Failure_Retries_Then_Delivers() {
	let transport = Arc::new(FakeTransport::new());

	transport.fail_next([FakeError::Transient("temporary")]);

	let proactor = proactor(&transport, config(8, 8, 3));

	proactor.submit(job("cocoon", "retry-me"));

	wait_until(|| proactor.metrics().delivered.Value() == 1).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.retried.Value(), 1);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(snapshot.dropped.Value(), 0);

	assert_eq!(snapshot.queued_offline.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert!(snapshot.last_gaps.is_empty());

	assert_eq!(transport.calls(), 2);

	assert_eq!(transport.delivered_methods(), vec!["retry-me"]);

	assert_eq!(transport.delivered_count(), 1);
}

#[tokio::test]
async fn First_Attempt_Success_Does_Not_Count_Retry() {
	let transport = Arc::new(FakeTransport::new());

	let proactor = proactor(&transport, config(8, 8, 3));

	proactor.submit(job("cocoon", "straight-through"));

	wait_until(|| proactor.metrics().delivered.Value() == 1).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.delivered.Value(), 1);

	assert_eq!(snapshot.retried.Value(), 0);

	assert_eq!(snapshot.failed.Value(), 0);

	assert_eq!(transport.calls(), 1);
}
