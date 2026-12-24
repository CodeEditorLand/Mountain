//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Clear: Clear

impl Struct {
	/// Clears the buffer content.
	pub fn Clear(&mut self) { self.Buffer.clear(); }
}

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;
