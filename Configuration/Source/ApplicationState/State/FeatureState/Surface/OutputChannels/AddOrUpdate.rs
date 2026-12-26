//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::AddOrUpdate: AddOrUpdate

impl Struct {

	/// Adds or updates an output channel.
	#[cfg(not(feature = "ReactorOutput"))]
	pub fn AddOrUpdate(&self, id:String, channel:OutputChannelStateDTO) {
		let _ = self.OutputChannels.insert(id, channel);

		dev_log!("output", "[OutputChannelState] Output channel added/updated");
	}

	/// Adds or updates an output channel through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorOutput` this is an `async fn` that awaits the typed
	/// `AddOrUpdate` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map insert.
	#[cfg(feature = "ReactorOutput")]
	pub async fn AddOrUpdate(&self, id:String, channel:OutputChannelStateDTO) {
		self.OutputChannels.AddOrUpdate(id, channel).await;

		dev_log!("output", "[OutputChannelState] Output channel added/updated");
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
