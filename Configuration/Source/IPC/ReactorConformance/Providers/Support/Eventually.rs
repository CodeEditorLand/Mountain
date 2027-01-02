//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Eventually: bounded condition poll
//!
//! ## Contract
//!
//! - `Fn(Condition)` polls `Condition` up to 2000 times, sleeping one
//!   millisecond between polls, and returns as soon as it is true.
//!
//! ## Limits
//!
//! - The wait is bounded by iteration count, not a wall-clock deadline; a
//!   never-holding condition panics with
//!   `"condition did not hold within the bounded wait"`.

/// Poll `Condition` with short sleeps for a bounded number of iterations.
pub async fn Fn(mut Condition: impl FnMut() -> bool) {
	for _ in 0..2000 {
		if Condition() {
			return;
		}

		tokio::time::sleep(Duration::from_millis(1)).await;
	}

	panic!("condition did not hold within the bounded wait");
}

use std::time::Duration;
