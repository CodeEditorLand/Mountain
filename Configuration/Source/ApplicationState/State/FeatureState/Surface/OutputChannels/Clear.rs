//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Clear: Clear

impl SurfaceOutputChannels {

	/// Clears all output channels.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.OutputChannels.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.OutputChannels.remove(&ID);
		}

		dev_log!("output", "[OutputChannelState] All output channels cleared");
	}

	/// Clears all output channels through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorOutput` this is an `async fn` that awaits the typed
	/// `Clear` command's reply after the empty snapshot is published. The
	/// default mode signature is the synchronous map clear.
	#[cfg(feature = "ReactorOutput")]
	pub async fn Clear(&self) {
		self.OutputChannels.Clear().await;

		dev_log!("output", "[OutputChannelState] All output channels cleared");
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
