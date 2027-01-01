//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Replace: Replace

impl SurfaceOutputChannelStateDTO {

	/// Replaces the whole buffer content with size validation.
	///
	/// Matches upstream `IOutputChannel.replace` (`extHostOutput.ts:62-68`):
	/// the buffer becomes the supplied value; a replacement over 10,000,000
	/// bytes is refused and leaves the existing buffer untouched.
	///
	/// # Errors
	///
	/// Returns an error when `Content` exceeds 10,000,000 bytes.
	pub fn Replace(&mut self, Content:&str) -> Result<(), String> {
		if Content.len() > MaxBufferSize {
			return Err(format!(
				"Buffer would exceed maximum size of {} bytes",

				MaxBufferSize
			));
		}

		self.Buffer.clear();

		self.Buffer.push_str(Content);

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::{
	SurfaceOutputChannelStateDTO,
	Support::MaxBufferSize::Const as MaxBufferSize,
};
