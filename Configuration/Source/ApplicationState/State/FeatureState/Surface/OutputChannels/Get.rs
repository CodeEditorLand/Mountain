//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Get: Get

impl Struct {
	/// Gets an output channel by its ID.
	pub fn Get(&self, id:&str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.read(id, |_, Channel| Channel.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;
