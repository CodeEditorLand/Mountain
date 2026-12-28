//! # LibraryMountain::RunTime::Execute::ReactorLanes::Test::Support: deterministic test helpers
//!
//! ## Contract
//!
//! - `Until(Condition)` yields to the Tokio scheduler up to a bounded number of
//!   turns until `Condition` returns true, then panics if it never does.
//!
//! ## Limits
//!
//! - Polls cooperatively with `yield_now`; only for conditions satisfied by
//!   tasks on the current runtime without waiting on wall-clock time.

/// Yields until `Condition` holds, panicking after a bounded number of turns.
pub async fn Until<F:FnMut() -> bool>(mut Condition:F) {

	for _ in 0..1_000 {
		if Condition() {
			return;
		}

		tokio::task::yield_now().await;
	}

	assert!(
		Condition(),

		"condition did not become true within the yield budget"
	);
}
