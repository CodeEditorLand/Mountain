//! # LibraryMountain::Environment::Language::EmbeddingProviderRefresh::Test: tests for the pure embedding-refresh scheduling decision

use super::Should_Schedule::Fn as Should_Schedule;

/// A refresh is scheduled only when a non-empty handle was pruned and a Tokio
/// runtime is available to own the detached task; every other combination
/// stays unscheduled and never panics.
#[test]
fn schedules_only_with_a_pruned_handle_and_a_runtime() {
	assert!(Should_Schedule(true, true));

	assert!(!Should_Schedule(false, true));

	assert!(!Should_Schedule(true, false));

	assert!(!Should_Schedule(false, false));
}
