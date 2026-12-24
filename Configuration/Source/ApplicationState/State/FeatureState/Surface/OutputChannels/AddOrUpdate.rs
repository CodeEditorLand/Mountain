//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::AddOrUpdate: AddOrUpdate

impl Struct {
	/// Adds or updates an output channel.
	pub fn AddOrUpdate(&self, id:String, channel:OutputChannelStateDTO) {
		let _ = self.OutputChannels.insert(id, channel);

		dev_log!("output", "[OutputChannelState] Output channel added/updated");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;
