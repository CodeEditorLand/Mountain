//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Lifecycle::GrantNext: hand a free lock to the next waiter

/// Hand a free lock to the first waiter whose receiver is still alive.
pub fn Fn(State:&mut ExtensionState::ContractExtensionState) {

	while let Some(Waiter) = State.Waiters.pop_front() {
		match Waiter.Sender.send(()) {
			Ok(()) => {
				State.Held = Some(Waiter.RequestID);

				State.HeldWindow = Waiter.WindowID;

				return;
			},

			Err(_) => {
				// The waiter was cancelled before it could be woken; skip it.
			},
		}
	}

	State.Held = None;

	State.HeldWindow = None;
}

use super::super::Contract::ExtensionState;
