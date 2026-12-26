//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Count: Count

impl Struct {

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::Struct,
	},
	dev_log,
};
