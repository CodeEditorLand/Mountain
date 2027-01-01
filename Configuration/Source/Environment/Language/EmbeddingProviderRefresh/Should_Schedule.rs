//! # LibraryMountain::Environment::Language::EmbeddingProviderRefresh::Should_Schedule: pure scheduling decision

/// Whether a synchronous prune should schedule the detached embedding
/// model-set refresh: only when a non-empty handle was pruned and a Tokio
/// runtime handle is available to own the spawned task.
pub(crate) fn Fn(Has_Handle: bool, Runtime_Available: bool) -> bool {
	Has_Handle && Runtime_Available
}
