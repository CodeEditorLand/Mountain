//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lifecycle::Release_Window: release window locks

/// Releases every lock and waiter owned by one window.
pub fn Fn(WindowID: &str) {
	#[cfg(not(feature = "ReactorExtensionLock"))]
	{
		let mut Table = Map::Fn().lock();

		super::super::super::Table::Lifecycle::Release_Window::Fn(
			&mut Table, WindowID,
		);
	}

	#[cfg(feature = "ReactorExtensionLock")]
	{
		use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Runtime;

		// Synchronous hook: enqueue through the router; every extension actor
		// applies the release in FIFO order before any later routed acquire.
		Runtime::ReleaseWindowSync(WindowID);
	}
}

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Query::Map;
