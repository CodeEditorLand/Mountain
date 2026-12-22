//! # LibraryMountain::ApplicationState::State::FeatureState::OutputChannels: output channel table
//!
//! ## Contract
//!
//! - `OutputChannelState`: holds `OutputChannels`, a `BBTreeMap<String,
//!   OutputChannelStateDTO>` keyed by channel id behind `Arc`.
//! - `GetAll() -> HashMap<String, OutputChannelStateDTO>`: clones every stored
//!   channel.
//! - `Get(<ID>) -> Option<OutputChannelStateDTO>`: clones the channel under
//!   `<ID>`, or `None` when absent.
//! - `AddOrUpdate(<ID>, <Channel>) -> ()`: inserts or replaces the channel.
//! - `Remove(<ID>) -> ()`, `Clear() -> ()`, `Count() -> usize` and
//!   `Contains(<ID>) -> bool`: mutate and report the table.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored channel.
//! - Refuses an unknown `<ID>`: `Get` returns `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.
//! - Does not validate `<Channel>` or cap the number of channels.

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
