//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::UpdateTitle: UpdateTitle

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Sets an existing terminal's dynamic title through the registry reactor.
	///
	/// Returns `true` when the terminal existed and the snapshot was published;
	/// an absent id is ignored and returns `false`.
	pub async fn UpdateTitle(&self, id:u64, title:String) -> bool {
		self.Reactor.UpdateTitle(id, title).await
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
