//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::InsertRevivedID: InsertRevivedID

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Records a revived old-id to new-id mapping through the registry reactor.
	pub async fn InsertRevivedID(&self, OldID:u64, NewID:u64) {
		self.Reactor.InsertRevivedID(OldID, NewID).await;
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
