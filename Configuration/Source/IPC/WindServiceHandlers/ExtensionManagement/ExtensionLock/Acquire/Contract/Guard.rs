//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Contract::Guard: drop guard for an acquired lock

pub mod Drop;

/// Removes a queued waiter on drop and releases a lock that was granted but
/// never observed.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire)
struct ContractGuardRow
{
	/// Extension id whose table entry the guard cleans up.
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire) ExtensionID:
		String,

	/// Request id to remove from the queue or release.
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire) RequestID:
		String,

	/// Handle to the owning extension's lock reactor, used for synchronous
	/// cleanup on drop under `ReactorExtensionLock`.
	#[cfg(feature = "ReactorExtensionLock")]
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire) Actor:
		::Reactor::Actor::ReactorHandle::ReactorHandle<LockCommand>,

	/// Whether the guard still owns cleanup; cleared once the wait resolves.
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire) Armed:
		bool,
}

#[cfg(feature = "ReactorExtensionLock")]
use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command::Command as LockCommand;