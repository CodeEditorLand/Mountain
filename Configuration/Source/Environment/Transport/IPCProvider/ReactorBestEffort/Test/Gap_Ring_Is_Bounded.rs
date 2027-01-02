//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Gap_Ring_Is_Bounded: the gap registry retains only the newest entries
//!
//! ## Contract
//!
//! - Five failed jobs with a gap capacity of two MUST count `failed == 5` and
//!   retain only the newest two gaps (methods `fail-3`, `fail-4`; sequences 4
//!   and 5) with `gaps_evicted == 3`.
//! - Overflow drops and delivery failures MUST share the same bounded ring.
//!
//! ## Limits
//!
//! - Zero backoff and one attempt keep the test fast and deterministic.

#[tokio::test]
async fn Gap_Ring_Retains_Only_Newest_Failures() {
	let transport = Arc::new(FakeTransport::new());

	transport.fail_next((0..5).map(|_| FakeError::Transient("down")));

	let proactor = proactor(&transport, config(8, 2, 1));

	for index in 0..5 {
		proactor.submit(job("cocoon", &format!("fail-{index}")));
	}

	wait_until(|| proactor.metrics().failed.Value() == 5).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.submitted.Value(), 5);

	assert_eq!(snapshot.failed.Value(), 5);

	assert_eq!(snapshot.delivered.Value(), 0);

	assert_eq!(snapshot.pending.Value(), 0);

	assert_eq!(snapshot.last_gaps.len(), 2);

	assert_eq!(snapshot.gaps_evicted.Value(), 3);

	assert!(
		snapshot
			.last_gaps
			.iter()
			.all(|gap| gap.kind == GapKind::Failed && gap.attempts == 1)
	);

	assert_eq!(
		snapshot
			.last_gaps
			.iter()
			.map(|gap| gap.method.as_str())
			.collect::<Vec<_>>(),
		vec!["fail-3", "fail-4"]
	);

	assert_eq!(
		snapshot.last_gaps.iter().map(|gap| gap.sequence).collect::<Vec<_>>(),
		vec![4, 5]
	);
}

#[tokio::test]
async fn Gap_Ring_Is_Shared_By_Drops_And_Failures() {
	let transport = Arc::new(FakeTransport::new());

	transport.fail_next([FakeError::Transient("down")]);

	let proactor = proactor(&transport, config(1, 2, 1));

	// The worker has not run yet: pushing three jobs into a one-slot lane drops
	// the two oldest (seq 1 and 2) and retains `dropped-last`.
	proactor.submit(job("cocoon", "dropped-0"));

	proactor.submit(job("cocoon", "dropped-1"));

	proactor.submit(job("cocoon", "dropped-last"));

	wait_until(|| proactor.metrics().failed.Value() == 1).await;

	let snapshot = proactor.metrics();

	assert_eq!(snapshot.dropped.Value(), 2);

	assert_eq!(snapshot.failed.Value(), 1);

	assert_eq!(snapshot.delivered.Value(), 0);

	assert_eq!(snapshot.last_gaps.len(), 2);

	assert_eq!(snapshot.gaps_evicted.Value(), 1);

	assert_eq!(snapshot.last_gaps[0].kind, GapKind::Dropped);

	assert_eq!(snapshot.last_gaps[0].method, "dropped-1");

	assert_eq!(snapshot.last_gaps[1].kind, GapKind::Failed);

	assert_eq!(snapshot.last_gaps[1].method, "dropped-last");

	assert_eq!(snapshot.last_gaps[1].sequence, 3);
}

use std::sync::Arc;

use super::{
	super::GapKind,
	Support::{FakeError, FakeTransport, config, job, proactor, wait_until},
};
