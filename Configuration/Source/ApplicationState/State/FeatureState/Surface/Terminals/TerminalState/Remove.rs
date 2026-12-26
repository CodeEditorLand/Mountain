//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Remove: Remove

impl Struct {

	/// Removes a terminal by its ID.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn Remove(&self, id:u64) {
		let Guard = self.Inner.lock();

		Guard.ActiveTerminals.remove(&id);

		drop(Guard);

		dev_log!(
			"terminal",

			"[TerminalState] Terminal removed with ID: {}",

			id
		);
	}

	/// Removes a terminal by its ID through the owning registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` that awaits the typed
	/// `Remove` command's reply after the new snapshot is published. It returns
	/// the removed shared `Arc<TerminalStateDTO>` when the id existed, or
	/// `None` when it was absent; `DisposeTerminal` drops that handle to close
	/// the PTY. The default mode signature returns `()`.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn Remove(&self, id:u64) -> Option<Arc<TerminalStateDTO>> {
		let Removed = self.Reactor.Remove(id).await;

		dev_log!(
			"terminal",

			"[TerminalState] Terminal removed with ID: {}",

			id
		);

		Removed
	}
}

use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorTerminalState"))]
use bbtree::BBTreeMap;

#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::Struct,
	},
	dev_log,
};
