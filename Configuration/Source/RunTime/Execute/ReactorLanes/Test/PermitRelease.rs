//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::PermitRelease: permits release on every settlement
//!
//! ## Contract
//!
//! - Completion releases the lane permit and slab entry, counts `Completed` and
//!   allows the next submission on the same lane.
//! - A panicking task releases the permit and slab entry, counts `Panicked` and
//!   propagates its panic through the `JoinHandle`.
//! - An aborted (dropped) task releases the permit and slab entry and counts
//!   `Dropped`.

use super::super::{Handle::Handle, Lane::Enum as Lane};

#[tokio::test]
async fn CompletionReleasesPermitAndTracking() {

	let Lanes = Handle::New([1, 1, 1]);

	let First = Lanes.Submit(Lane::Normal, async { 7 }).await;

	assert_eq!(First.await.unwrap(), 7);

	let AfterFirst = Lanes.Metrics();

	assert_eq!(AfterFirst.Normal.Active, 0);

	assert_eq!(AfterFirst.Normal.Submitted, 1);

	assert_eq!(AfterFirst.Normal.Completed, 1);

	assert_eq!(AfterFirst.Normal.Panicked, 0);

	assert_eq!(AfterFirst.Normal.Dropped, 0);

	assert_eq!(AfterFirst.Tracked, 0);

	// The single permit is reusable.
	let Second = Lanes.Submit(Lane::Normal, async { 8 }).await;

	assert_eq!(Second.await.unwrap(), 8);

	assert_eq!(Lanes.Metrics().Normal.Completed, 2);
}

#[tokio::test]
async fn PanicReleasesPermitAndTracking() {

	let Lanes = Handle::New([1, 1, 1]);

	let Panicking = Lanes
		.Submit(Lane::Interactive, async {
			panic!("lane task panic");
		})
		.await;

	let Joined = Panicking.await;

	assert!(Joined.is_err());

	assert!(Joined.unwrap_err().is_panic());

	let AfterPanic = Lanes.Metrics();

	assert_eq!(AfterPanic.Interactive.Active, 0);

	assert_eq!(AfterPanic.Interactive.Waiting, 0);

	assert_eq!(AfterPanic.Interactive.Submitted, 1);

	assert_eq!(AfterPanic.Interactive.Completed, 0);

	assert_eq!(AfterPanic.Interactive.Panicked, 1);

	assert_eq!(AfterPanic.Interactive.Dropped, 0);

	assert_eq!(AfterPanic.Tracked, 0);

	// The permit was released by the unwind; the lane still admits work.
	let Next = Lanes.Submit(Lane::Interactive, async { 9 }).await;

	assert_eq!(Next.await.unwrap(), 9);

	assert_eq!(Lanes.Metrics().Interactive.Completed, 1);

	assert_eq!(Lanes.Metrics().Interactive.Panicked, 1);
}

#[tokio::test]
async fn AbortReleasesPermitAndTracking() {

	let Lanes = Handle::New([1, 1, 1]);

	let Task =
		Lanes.Submit(Lane::Background, std::future::pending::<()>()).await;

	super::Support::Until(|| Lanes.Metrics().Background.Active == 1).await;

	assert_eq!(Lanes.Metrics().Tracked, 1);

	Task.abort();

	let Joined = Task.await;

	assert!(Joined.is_err());

	assert!(Joined.unwrap_err().is_cancelled());

	let AfterAbort = Lanes.Metrics();

	assert_eq!(AfterAbort.Background.Active, 0);

	assert_eq!(AfterAbort.Background.Submitted, 1);

	assert_eq!(AfterAbort.Background.Completed, 0);

	assert_eq!(AfterAbort.Background.Panicked, 0);

	assert_eq!(AfterAbort.Background.Dropped, 1);

	assert_eq!(AfterAbort.Tracked, 0);

	let Next = Lanes.Submit(Lane::Background, async { 5 }).await;

	assert_eq!(Next.await.unwrap(), 5);
}
