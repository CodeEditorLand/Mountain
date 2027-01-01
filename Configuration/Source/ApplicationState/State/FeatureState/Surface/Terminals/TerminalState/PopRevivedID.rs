//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::PopRevivedID: PopRevivedID

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {

	/// Pops the revived mapping for `OldID` through the registry reactor.
	///
	/// Each entry is removed on its first successful lookup, preserving the
	/// pop-once discipline of the default `with_revived(|Map| Map.remove(..))`.
	pub async fn PopRevivedID(&self, OldID:u64) -> Option<u64> {
		self.Reactor.PopRevivedID(OldID).await
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
