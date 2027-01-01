//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Count: Count

impl SurfaceOutputChannels {

	/// Gets the count of output channels.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OutputChannels.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Gets the count of output channels in the latest immutable snapshot.
	#[cfg(feature = "ReactorOutput")]
	pub fn Count(&self) -> usize {
		self.OutputChannels.Read(|Channels| Channels.len())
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
