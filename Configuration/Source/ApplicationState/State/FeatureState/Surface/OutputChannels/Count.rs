//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Count: Count

impl Struct {
	/// Gets the count of output channels.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OutputChannels.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;
