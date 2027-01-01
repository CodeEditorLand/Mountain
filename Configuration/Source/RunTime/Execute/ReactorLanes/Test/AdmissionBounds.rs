//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::AdmissionBounds: per-lane admission bounds
//!
//! ## Contract
//!
//! - A lane with capacity 1 admits one running task; a second submission waits
//!   in the caller until the first task releases its permit.
//! - A saturated lane does not block a different lane.
//! - The waiting gauge counts the blocked submitter and returns to zero when it
//!   is admitted or cancelled.

use std::{sync::Arc, time::Duration};

use tokio::sync::Semaphore;

use super::super::{Handle::Handle, Lane::ReactorLanesLaneEnum as Lane};

#[tokio::test]
async fn AdmissionIsBoundedPerLaneAndIndependentAcrossLanes() {

	let Lanes = Handle::New([1, 1, 1]);

	let Gate = Arc::new(Semaphore::new(0));

	let FirstGate = Arc::clone(&Gate);

	let First = Lanes
		.Submit(Lane::Interactive, async move {
			let _Permit = FirstGate.acquire().await.unwrap();

			1
		})
		.await;

	super::Support::Until(|| Lanes.Metrics().Interactive.Active == 1).await;

	// A second Interactive submission cannot be admitted while the first
	// task holds the lane's only permit.
	let SecondLanes = Lanes.clone();

	let SecondGate = Arc::clone(&Gate);

	let mut Second = tokio::spawn(async move {
		SecondLanes
			.Submit(Lane::Interactive, async move {
				let _Permit = SecondGate.acquire().await.unwrap();

				2
			})
			.await
	});

	super::Support::Until(|| Lanes.Metrics().Interactive.Waiting == 1).await;

	assert!(!Second.is_finished());

	let Bounded = Lanes.Metrics();

	assert_eq!(Bounded.Interactive.Active, 1);

	assert_eq!(Bounded.Interactive.Waiting, 1);

	assert_eq!(Bounded.Interactive.Submitted, 1);

	assert_eq!(Bounded.Interactive.Completed, 0);

	// Another lane has its own permit and is not delayed by Interactive.
	let Other = Lanes.Submit(Lane::Normal, async { 3 }).await;

	assert_eq!(Other.await.unwrap(), 3);

	assert_eq!(Lanes.Metrics().Normal.Completed, 1);

	// Releasing the first task's gate admits the waiting submission.
	Gate.add_permits(1);

	assert_eq!(
		tokio::time::timeout(Duration::from_secs(1), Second)
			.await
			.expect("waiting submission is admitted after a permit is released")
			.expect("submitter task did not panic")
			.await
			.unwrap(),

		2
	);

	assert_eq!(First.await.unwrap(), 1);

	let Drained = Lanes.Metrics();

	assert_eq!(Drained.Interactive.Active, 0);

	assert_eq!(Drained.Interactive.Waiting, 0);

	assert_eq!(Drained.Interactive.Submitted, 2);

	assert_eq!(Drained.Interactive.Completed, 2);

	assert_eq!(Drained.Tracked, 0);
}

#[tokio::test]
async fn CancelledWaiterReleasesItsGaugeAndSpawnsNothing() {

	let Lanes = Handle::New([1, 1, 1]);

	let Gate = Arc::new(Semaphore::new(0));

	let FirstGate = Arc::clone(&Gate);

	let First = Lanes
		.Submit(Lane::Interactive, async move {
			let _Permit = FirstGate.acquire().await.unwrap();

			1
		})
		.await;

	super::Support::Until(|| Lanes.Metrics().Interactive.Active == 1).await;

	assert!(
		tokio::time::timeout(
			Duration::from_millis(20),

			Lanes.Submit(Lane::Interactive, async { 2 }),
		)
		.await
		.is_err(),

		"a full lane must not admit another task"
	);

	let AfterCancel = Lanes.Metrics();

	assert_eq!(AfterCancel.Interactive.Active, 1);

	assert_eq!(AfterCancel.Interactive.Waiting, 0);

	assert_eq!(AfterCancel.Interactive.Submitted, 1);

	assert_eq!(AfterCancel.Tracked, 1);

	Gate.add_permits(1);

	assert_eq!(First.await.unwrap(), 1);

	assert_eq!(Lanes.Metrics().Interactive.Active, 0);

	assert_eq!(Lanes.Metrics().Interactive.Completed, 1);

	assert_eq!(Lanes.Metrics().Tracked, 0);
}
