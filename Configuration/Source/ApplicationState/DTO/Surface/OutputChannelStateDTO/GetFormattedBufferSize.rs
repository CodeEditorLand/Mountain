//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::GetFormattedBufferSize: GetFormattedBufferSize

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::FormatBytes::Fn as FormatBytes;

impl Struct {
	/// Returns the current buffer size as a human-readable string.
	pub fn GetFormattedBufferSize(&self) -> String {
		FormatBytes(self.Buffer.len())
	}
}
