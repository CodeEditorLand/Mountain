//! # OutputChannelState Module (ApplicationState)
//!
//! ## RESPONSIBILITIES
//! Manages output channel state including output metadata, content, and
//! presentation state.
//!
//! ## ARCHITECTURAL ROLE
//! OutputChannelState is part of the **FeatureState** module, representing
//! output channel state organized by channel ID.
//!
//! ## KEY COMPONENTS
//! - OutputChannelState: Main struct containing output channels map
//! - Default: Initialization implementation
//! - Helper methods: Output channel manipulation utilities
//!
//! ## ERROR HANDLING
//! - Thread-safe access via `Arc<Mutex<...>>`
//! - Proper lock error handling with `MapLockError` helpers
//!
//! ## LOGGING
//! State changes are logged at appropriate levels (debug, info, warn, error).
//!
//! ## PERFORMANCE CONSIDERATIONS
//! - Lock mutexes briefly and release immediately
//! - Avoid nested locks to prevent deadlocks
//! - Use Arc for shared ownership across threads
//!
//! ## TODO
//! - [ ] Add output channel validation invariants
//! - [ ] Implement output channel lifecycle events
//! - [ ] Add output channel metrics collection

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
