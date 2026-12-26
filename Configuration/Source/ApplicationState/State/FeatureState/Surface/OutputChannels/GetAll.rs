//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::GetAll: GetAll

impl Struct {

	/// Gets all output channels.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn GetAll(&self) -> HashMap<String, OutputChannelStateDTO> {
		self.OutputChannels.range_cloned::<String, _>(..).collect()
	}

	/// Gets all output channels from the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn GetAll(&self) -> HashMap<String, OutputChannelStateDTO> {
		self.OutputChannels.Read(|Channels| {
			Channels
				.iter()
				.map(|(Identifier, Channel)| {
					(Identifier.clone(), (**Channel).clone())
				})
				.collect()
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
