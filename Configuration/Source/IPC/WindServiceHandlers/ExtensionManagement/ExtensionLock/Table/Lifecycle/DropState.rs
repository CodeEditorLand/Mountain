//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle::DropState: drop an empty extension entry
//!

use std::collections::HashMap;

use super::super::Contract::ExtensionState;

/// Drop an extension's entry once nothing holds or waits for it.
pub fn Fn(
	Entries:&mut HashMap<String, ExtensionState::Struct>,

	ExtensionID:&str,
) {
	let Empty = Entries
		.get(ExtensionID)
		.is_some_and(|State| State.Held.is_none() && State.Waiters.is_empty());

	if Empty {
		Entries.remove(ExtensionID);
	}
}
