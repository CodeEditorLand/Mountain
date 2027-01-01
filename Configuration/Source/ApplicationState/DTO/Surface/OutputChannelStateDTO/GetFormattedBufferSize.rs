//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::GetFormattedBufferSize: GetFormattedBufferSize

impl SurfaceOutputChannelStateDTO {

	/// Returns the current buffer size as a human-readable string.
	pub fn GetFormattedBufferSize(&self) -> String {
		FormatBytes(self.Buffer.len())
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::{
	SurfaceOutputChannelStateDTO,
	Support::FormatBytes::Fn as FormatBytes,
};
