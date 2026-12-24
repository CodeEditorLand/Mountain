//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle::Release_Window: release every lock owned by a window
//!

/// Releases every lock and waiter owned by one window. A held lock is handed
/// to the next waiter in line; empty entries are removed.
pub fn Fn(
	Entries:&mut HashMap<String, ExtensionState::Struct>,

	WindowID:&str,
) {
	let Keys:Vec<String> = Entries.keys().cloned().collect();

	for Key in Keys {
		let Some(State) = Entries.get_mut(&Key) else {
			continue;
		};

		State.Waiters.retain(|Each| Each.WindowID.as_deref() != Some(WindowID));

		if State.HeldWindow.as_deref() == Some(WindowID) {
			State.Held = None;

			State.HeldWindow = None;

			super::GrantNext::Fn(State);
		}
	}

	Entries
		.retain(|_, State| State.Held.is_some() || !State.Waiters.is_empty());
}

use std::collections::HashMap;

use super::super::Contract::ExtensionState;
