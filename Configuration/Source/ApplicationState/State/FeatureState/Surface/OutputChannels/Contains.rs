//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Contains: Contains

impl SurfaceOutputChannels {

	/// Checks if an output channel exists.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Contains(&self, id:&str) -> bool {
		self.OutputChannels.contains_key(id)
	}

	/// Checks if an output channel exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn Contains(&self, id:&str) -> bool {
		self.OutputChannels.Read(|Channels| Channels.contains_key(id))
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
