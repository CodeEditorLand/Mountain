//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle::DropState: drop an empty extension entry

/// Drop an extension's entry once nothing holds or waits for it.
pub fn Fn(
	Entries: &mut bbtree::unsync::BBTreeMap<
		String,
		ExtensionState::ContractExtensionState,
	>,

	ExtensionID: &str,
) {
	let Empty = Entries
		.get(ExtensionID)
		.is_some_and(|State| State.Held.is_none() && State.Waiters.is_empty());

	if Empty {
		Entries.remove(ExtensionID);
	}
}

use super::super::Contract::ExtensionState;
