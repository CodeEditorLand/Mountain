//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::ImplDefault: ImplDefault

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"output",
			"[OutputChannelState] Initializing default output channel state..."
		);

		Self { OutputChannels:Arc::new(BBTreeMap::new()) }
	}
}
