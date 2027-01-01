//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorOutput"))]
impl Default for SurfaceOutputChannels {

	fn default() -> Self {
		dev_log!(
			"output",

			"[OutputChannelState] Initializing default output channel state..."
		);

		Self { OutputChannels:Arc::new(BBTreeMap::new()) }
	}
}

/// `ReactorOutput` mode: the handle starts with an empty snapshot and spawns
/// nothing, so `default()` stays valid outside a Tokio runtime; the actor
/// starts lazily on the first async write.
#[cfg(feature = "ReactorOutput")]
impl Default for SurfaceOutputChannels {

	fn default() -> Self {
		dev_log!(
			"output",

			"[OutputChannelState] Initializing default output channel state..."
		);

		Self { OutputChannels:super::Reactor::Handle::Handle::new() }
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels,
	},
	dev_log,
};
