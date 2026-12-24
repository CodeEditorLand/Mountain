//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::GetAll: GetAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;

impl Struct {
	/// Gets all output channels.
	pub fn GetAll(&self) -> HashMap<String, OutputChannelStateDTO> {
		self.OutputChannels.range_cloned::<String, _>(..).collect()
	}
}
