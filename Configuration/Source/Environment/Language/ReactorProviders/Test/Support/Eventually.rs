//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support::Eventually: Eventually

/// Poll `condition` with short sleeps for a bounded number of iterations.
pub async fn Fn(mut condition: impl FnMut() -> bool) {
	for _ in 0..2000 {
		if condition() {
			return;
		}

		tokio::time::sleep(Duration::from_millis(1)).await;
	}

	panic!("condition did not hold within the bounded wait");
}

use std::time::Duration;
