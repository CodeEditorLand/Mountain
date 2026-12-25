//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Clear: Clear

impl Struct {
	/// Clears all output channels.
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
