//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lifecycle::Release_Window: release window locks

/// Releases every lock and waiter owned by one window.
pub fn Fn(WindowID:&str) {
	let mut Table = Map::Fn().lock();

	super::super::super::Table::Lifecycle::Release_Window::Fn(
		&mut Table, WindowID,
	);
}

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Query::Map;
