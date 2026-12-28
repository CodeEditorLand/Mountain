//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Get: Get

impl Struct {

	/// Gets an output channel by its ID.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Get(&self, id:&str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.read(id, |_, Channel| Channel.clone())
	}

	/// Gets an output channel by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn Get(&self, id:&str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.Read(|Channels| {
			Channels.get(id).map(|Channel| (**Channel).clone())
		})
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
