//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::InLaneScope: in-lane marker
//!
//! ## Contract
//!
//! - `InLane::Fn()` is false outside lane tasks, true inside a task admitted by
//!   `Handle::Submit`, and false again in the caller after it completes or
//!   panics.

use super::super::{Handle::Handle, InLane, Lane::Enum as Lane};

#[test]
fn OutsideALaneTaskTheMarkerIsFalse() {

	assert!(!InLane::Fn());
}

#[tokio::test]
async fn MarkerIsSetInsideAdmittedTaskAndClearedAfterwards() {

	let Lanes = Handle::New([1, 1, 1]);

	let Seen = Lanes
		.Submit(Lane::Normal, async { InLane::Fn() })
		.await
		.await
		.expect("lane task completes");

	assert!(Seen);

	assert!(!InLane::Fn());

	let Panicking = Lanes
		.Submit(Lane::Normal, async {
			assert!(InLane::Fn());

			panic!("lane task panic");
		})
		.await;

	assert!(Panicking.await.is_err());

	assert!(!InLane::Fn());

	// The panicking task released its permit; the marker stays per task.
	let Next = Lanes.Submit(Lane::Normal, async { InLane::Fn() }).await;

	assert!(Next.await.unwrap());
}
