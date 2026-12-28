//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::ReleaseSessionScope: release extension-host session state
//!
//! ## Contract
//!
//! - `Fn()`: releases every extension-host-owned registry that is reachable
//!   without the `MountainEnvironment` handle:
//!   `Environment::FileSystemProvider::Registry::Lookup::Clear`,
//!   `Environment::MountainEnvironment::SubscriptionProvider::ClearAll`,
//!   `Environment::Transport::StorageProvider::WatchExtensionStorage::Clear`,
//!   `Environment::Transport::StorageProvider::Sync::ClearSyncKeys` and
//!   `Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals`.
//!   The shared `Hosted::SessionScope` owners inside those registries clear
//!   their entries and advance their generation fence.
//! - This is the single session-scope release action for the reload/restart
//!   lifecycle (`RunTime::Lifecycle`) and the `HardKillCocoon` composite.
//!
//! ## Limits
//!
//! - Provider registration and the provider-handle counter need the
//!   `MountainEnvironment` handle; `LaunchAndManageCocoonSideCar` releases them
//!   immediately before spawning the next generation.
//! - Does not stop the supervised child; `StopProcessSupervisor` owns that and
//!   the lifecycle orders it before this phase.

/// Releases extension-host session-scope registries.
pub(crate) fn Fn() {

	// The extension host that owned every registered file-system provider is
	// gone; drop its scheme entries so later calls fail as unsupported rather
	// than reaching a dead sidecar.
	crate::Environment::FileSystemProvider::Registry::Lookup::Clear::Fn();

	// The extension host that owned every recorded listener handle is gone;
	// drop the reserved subscription bookkeeping as well.
	crate::Environment::MountainEnvironment::SubscriptionProvider::ClearAll::Fn(
	);

	// The extension host that owned every watched shared-storage extension and
	// every registered sync key is gone; drop those session-scoped records so
	// the next host cannot inherit them.
	crate::Environment::Transport::StorageProvider::WatchExtensionStorage::Clear();

	crate::Environment::Transport::StorageProvider::Sync::ClearSyncKeys::Fn();

	// The extension host that owned every ext-host terminal id is gone; drop
	// the ext-host -> host terminal ownership map as well.
	crate::Environment::Runtime::TerminalProvider::Extensions::ClearExtHostTerminals::Fn();
}
