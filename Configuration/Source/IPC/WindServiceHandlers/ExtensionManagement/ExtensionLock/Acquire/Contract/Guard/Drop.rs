//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Contract::Guard::Drop: release a dropped waiter
//!

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::{Contract::ExtensionState, Lifecycle::{DropState, GrantNext}, Query::Map};

impl Drop for super::Struct {
	fn drop(&mut self) {
		if !self.Armed {
			return;
		}

		let mut Table = Map::Fn().lock();

		if let Some(State) = Table.get_mut(&self.ExtensionID) {
			State.Waiters.retain(|Each| Each.RequestID != self.RequestID);

			if State.Held.as_deref() == Some(self.RequestID.as_str()) {
				State.Held = None;

				State.HeldWindow = None;

				GrantNext::Fn(State);
			}
		}

		DropState::Fn(&mut Table, &self.ExtensionID);
	}
}
