//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::GetAll: GetAll

impl SurfaceOutputChannels {

	/// Gets all output channels.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn GetAll(&self) -> BBTreeMap<String, OutputChannelStateDTO> {
		self.OutputChannels.range_cloned::<String, _>(..).collect()
	}

	/// Gets all output channels from the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn GetAll(&self) -> BBTreeMap<String, OutputChannelStateDTO> {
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

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels,
	},
	dev_log,
};
