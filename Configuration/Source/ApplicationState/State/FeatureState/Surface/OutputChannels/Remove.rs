//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Remove: Remove

impl Struct {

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
		State::FeatureState::Surface::OutputChannels::Struct,
	},
	dev_log,
};
