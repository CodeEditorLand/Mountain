//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Remove: Remove

impl SurfaceOutputChannels {

	/// Removes an output channel by its ID.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Remove(&self, id:&str) {
		self.OutputChannels.remove(id);

		dev_log!(
			"output",

			"[OutputChannelState] Output channel removed: {}",

			id
		);
	}

	/// Removes an output channel by its ID through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorOutput` this is an `async fn` that awaits the typed
	/// `Remove` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map removal.
	#[cfg(feature = "ReactorOutput")]
	pub async fn Remove(&self, id:&str) {
		self.OutputChannels.Remove(id).await;

		dev_log!(
			"output",

			"[OutputChannelState] Output channel removed: {}",

			id
		);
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
