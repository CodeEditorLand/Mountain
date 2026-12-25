//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Contains: Contains

impl Struct {
	/// Checks if an output channel exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.OutputChannels.contains_key(id)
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
