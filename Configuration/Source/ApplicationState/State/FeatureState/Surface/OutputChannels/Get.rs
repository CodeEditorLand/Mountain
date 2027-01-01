//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Get: Get

impl SurfaceOutputChannels {
	/// Gets an output channel by its ID.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Get(&self, id: &str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.read(id, |_, Channel| Channel.clone())
	}

	/// Gets an output channel by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn Get(&self, id: &str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.Read(|Channels| {
			Channels.get(id).map(|Channel| (**Channel).clone())
		})
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels,
	},
	dev_log,
};
