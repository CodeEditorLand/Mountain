//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Remove: Remove

impl Struct {
	/// Removes an output channel by its ID.
	pub fn Remove(&self, id:&str) {
		self.OutputChannels.remove(id);

		dev_log!(
			"output",
			"[OutputChannelState] Output channel removed: {}",
			id
		);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::Struct,
	},
	dev_log,
};
