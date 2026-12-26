//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::DirectSpawnDelivery: typed result delivery
//!
//! ## Contract
//!
//! - `Handle::Submit` returns a `JoinHandle` whose awaited output is the
//!   operation's own typed value, with no oneshot relay.
//! - `Submit::Fn` on the process-wide handle delivers a result the same way.
//! - A capacity greater than one runs that many tasks of a lane concurrently.

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use tokio::sync::Semaphore;

use super::super::{Handle::Handle, Lane::Enum as Lane, Submit};

#[tokio::test]
async fn DirectSpawnReturnsTypedOutput() {

	let Lanes = Handle::New([2, 2, 1]);

	let Value = Lanes
		.Submit(Lane::Normal, async { String::from("effect-result") })
		.await
		.await
		.expect("directly spawned task completes");

	assert_eq!(Value, "effect-result");

	let Snapshot = Lanes.Metrics();

	assert_eq!(Snapshot.Normal.Submitted, 1);

	assert_eq!(Snapshot.Normal.Completed, 1);

	assert_eq!(Snapshot.Normal.Active, 0);

	assert_eq!(Snapshot.Tracked, 0);
}

#[tokio::test]
async fn GlobalSubmitDeliversResult() {

	let Output = Submit::Fn(Lane::Normal, async { 42_u32 })
		.await
		.await
		.expect("global lane task completes");

	assert_eq!(Output, 42);

	let Snapshot = super::super::Global::Fn().Metrics();

	assert!(Snapshot.Normal.Submitted >= 1);

	assert!(Snapshot.Normal.Completed >= 1);

	assert!(Snapshot.Normal.Active <= Snapshot.Normal.Capacity);
}

#[tokio::test]
async fn LaneRunsUpToCapacityConcurrently() {

	let Lanes = Handle::New([1, 2, 1]);

	let Gate = Arc::new(Semaphore::new(0));

	let Running = Arc::new(AtomicUsize::new(0));

	let mut Tasks = Vec::new();

	for Index in 0..2 {
		let TaskGate = Arc::clone(&Gate);

		let TaskRunning = Arc::clone(&Running);

		let Task = Lanes
			.Submit(Lane::Normal, async move {
				TaskRunning.fetch_add(1, Ordering::SeqCst);

				let _Permit = TaskGate.acquire().await.unwrap();

				Index
			})
			.await;

		Tasks.push(Task);
	}

	super::Support::Until(|| Running.load(Ordering::SeqCst) == 2).await;

	let Snapshot = Lanes.Metrics();

	assert_eq!(Snapshot.Normal.Active, 2);

	assert_eq!(Snapshot.Normal.Submitted, 2);

	assert_eq!(Snapshot.Tracked, 2);

	Gate.add_permits(2);

	let mut Outputs = Vec::new();

	for Task in Tasks {
		Outputs.push(Task.await.unwrap());
	}

	Outputs.sort_unstable();

	assert_eq!(Outputs, vec![0, 1]);

	assert_eq!(Lanes.Metrics().Normal.Active, 0);

	assert_eq!(Lanes.Metrics().Tracked, 0);
}
