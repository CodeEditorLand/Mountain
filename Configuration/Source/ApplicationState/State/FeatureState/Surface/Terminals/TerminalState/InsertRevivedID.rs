//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::InsertRevivedID: InsertRevivedID

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {
	/// Records a revived old-id to new-id mapping through the registry reactor.
	pub async fn InsertRevivedID(&self, OldID: u64, NewID: u64) {
		self.Reactor.InsertRevivedID(OldID, NewID).await;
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
