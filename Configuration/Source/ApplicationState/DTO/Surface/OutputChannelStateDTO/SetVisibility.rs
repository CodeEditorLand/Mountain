//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::SetVisibility: SetVisibility

impl SurfaceOutputChannelStateDTO {
	/// Sets the visibility status.
	pub fn SetVisibility(&mut self, IsVisible: bool) {
		self.IsVisible = IsVisible;
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO;
