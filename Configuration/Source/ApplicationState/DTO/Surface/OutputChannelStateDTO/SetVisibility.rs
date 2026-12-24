//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::SetVisibility: SetVisibility

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;

impl Struct {
	/// Sets the visibility status.
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}
}
