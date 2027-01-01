//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::InLaneScope: in-lane marker
//!
//! ## Contract
//!
//! - `Hosted::Execution::InLane::Fn()` is false outside lane tasks, true inside
//!   a task admitted by `Handle::Submit`, and false again in the caller after
//!   it completes or panics.

use super::super::{Handle::Handle, Lane::ReactorLanesLaneEnum as Lane};

#[test]
fn OutsideALaneTaskTheMarkerIsFalse() {

	assert!(!Hosted::Execution::InLane::Fn());
}

#[tokio::test]
async fn MarkerIsSetInsideAdmittedTaskAndClearedAfterwards() {

	let Lanes = Handle::New([1, 1, 1]);

	assert!(
		Lanes
			.Submit(Lane::Normal, async { Hosted::Execution::InLane::Fn() })
			.await
			.await
			.expect("lane task completes")
	);

	assert!(!Hosted::Execution::InLane::Fn());

	assert!(
		Lanes
			.Submit(Lane::Normal, async {
				assert!(Hosted::Execution::InLane::Fn());

				panic!("lane task panic");
			})
			.await
			.await
			.is_err()
	);

	assert!(!Hosted::Execution::InLane::Fn());

	// The panicking task released its permit; the marker stays per task.
	let Next = Lanes
		.Submit(Lane::Normal, async { Hosted::Execution::InLane::Fn() })
		.await;

	assert!(Next.await.unwrap());
}
