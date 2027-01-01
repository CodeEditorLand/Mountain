//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle::Release_Window: release every lock owned by a window

/// Releases every lock and waiter owned by one window. A held lock is handed
/// to the next waiter in line; empty entries are removed.
pub fn Fn(
	Entries: &mut bbtree::unsync::BBTreeMap<
		String,
		ExtensionState::ContractExtensionState,
	>,

	WindowID: &str,
) {
	let Keys: Vec<String> = Entries.keys().cloned().collect();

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

	*Entries = std::mem::take(Entries)
		.into_iter()
		.filter(|(_, State)| State.Held.is_some() || !State.Waiters.is_empty())
		.collect();
}

use super::super::Contract::ExtensionState;
