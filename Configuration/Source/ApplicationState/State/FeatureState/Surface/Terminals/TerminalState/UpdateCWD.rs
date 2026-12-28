//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::UpdateCWD: UpdateCWD

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Sets an existing terminal's current working directory through the
	/// registry reactor.
	///
	/// Returns `true` when the terminal existed and the snapshot was published;
	/// an absent id is ignored and returns `false`.
	pub async fn UpdateCWD(&self, id:u64, cwd:std::path::PathBuf) -> bool {
		self.Reactor.UpdateCWD(id, Some(cwd)).await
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
