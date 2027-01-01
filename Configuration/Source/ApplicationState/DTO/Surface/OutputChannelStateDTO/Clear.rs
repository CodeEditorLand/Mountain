//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Clear: Clear

impl SurfaceOutputChannelStateDTO {

	/// Clears the buffer content.
	pub fn Clear(&mut self) { self.Buffer.clear(); }
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO;
