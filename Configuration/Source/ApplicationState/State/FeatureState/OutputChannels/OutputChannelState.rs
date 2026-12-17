//! # Mountain::ApplicationState::State::FeatureState::OutputChannels::OutputChannelState
//!
//! ## What this is
//!
//! Output channel state: a `BBTreeMap` of `OutputChannelStateDTO` keyed by
//! channel id with `GetAll`, `Get`, `AddOrUpdate`, `Remove`, `Clear`, `Count`
//! and `Contains`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: a missing id yields `None`.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	dev_log,
};

/// Output channels state containing channels by ID.
#[derive(Clone)]
pub struct OutputChannelState {
	/// Output channels organized by ID.
	pub OutputChannels:Arc<BBTreeMap<String, OutputChannelStateDTO>>,
}

impl Default for OutputChannelState {
	fn default() -> Self {
		dev_log!(
			"output",
			"[OutputChannelState] Initializing default output channel state..."
		);

		Self { OutputChannels:Arc::new(BBTreeMap::new()) }
	}
}

impl OutputChannelState {
	/// Gets all output channels.
	pub fn GetAll(&self) -> HashMap<String, OutputChannelStateDTO> {
		self.OutputChannels.range_cloned::<String, _>(..).collect()
	}

	/// Gets an output channel by its ID.
	pub fn Get(&self, id:&str) -> Option<OutputChannelStateDTO> {
		self.OutputChannels.read(id, |_, Channel| Channel.clone())
	}

	/// Adds or updates an output channel.
	pub fn AddOrUpdate(&self, id:String, channel:OutputChannelStateDTO) {
		let _ = self.OutputChannels.insert(id, channel);

		dev_log!("output", "[OutputChannelState] Output channel added/updated");
	}

	/// Removes an output channel by its ID.
	pub fn Remove(&self, id:&str) {
		self.OutputChannels.remove(id);

		dev_log!(
			"output",
			"[OutputChannelState] Output channel removed: {}",
			id
		);
	}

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

	/// Gets the count of output channels.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OutputChannels.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if an output channel exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.OutputChannels.contains_key(id)
	}
}
