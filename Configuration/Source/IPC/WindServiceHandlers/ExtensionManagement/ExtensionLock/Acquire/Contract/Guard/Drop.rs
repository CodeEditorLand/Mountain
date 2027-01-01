//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Contract::Guard::Drop: release a dropped waiter

impl Drop for super::ContractGuardRow {

	fn drop(&mut self) {
		if !self.Armed {
			return;
		}

		#[cfg(not(feature = "ReactorExtensionLock"))]
		{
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

		#[cfg(feature = "ReactorExtensionLock")]
		{
			use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::{
				Command::Command as LockCommand,
				Runtime::SendSync,
			};

			// Drop cannot await: enqueue cleanup synchronously. The actor stays
			// the sole mutator of lock state; `SendSync` never drops the
			// command when the bounded mailbox is full.
			SendSync(
				&self.Actor,

				LockCommand::DropWaiterOrRelease {
					extension:self.ExtensionID.clone(),
					request:self.RequestID.clone(),
				},
			);
		}
	}
}

use crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::{Contract::ExtensionState, Lifecycle::{DropState, GrantNext}, Query::Map};
