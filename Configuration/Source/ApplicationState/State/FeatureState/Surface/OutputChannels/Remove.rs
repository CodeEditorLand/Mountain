//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Remove: Remove

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;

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
