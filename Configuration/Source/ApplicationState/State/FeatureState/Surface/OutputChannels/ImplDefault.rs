//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"output",
			"[OutputChannelState] Initializing default output channel state..."
		);

		Self { OutputChannels:Arc::new(BBTreeMap::new()) }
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
