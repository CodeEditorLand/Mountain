//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::StopProcessSupervisor: stop the supervised Cocoon child
//!
//! ## Contract
//!
//! - `Fn()`: delegates to the shared `Sidecar::Stop_And_Log::Fn(Cocoon)` helper, which stops
//!   the `"cocoon"` supervisor child and waits up to 2 s for settlement while logging the
//!   historical `[CocoonShutdown]` lines.
//! - This is the single process-supervisor stop action for the reload/restart lifecycle and
//!   the `HardKillCocoon` composite.
//!
//! ## Limits
//!
//! - Does not clear session-scope registries; `ReleaseSessionScope` owns that and the lifecycle orders it after this phase.

/// Stops the supervised `"cocoon"` child.
pub(crate) async fn Fn() {
	crate::ProcessManagement::Sidecar::Stop_And_Log::Fn(
		crate::ProcessManagement::Sidecar::Kind::Kind::Cocoon,
	)
	.await;
}
