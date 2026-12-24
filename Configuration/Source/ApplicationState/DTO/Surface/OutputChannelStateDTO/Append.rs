//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Append: Append

impl Struct {
	/// Appends content to the buffer with size validation.
	///
	/// # Errors
	///
	/// Returns an error when the append would exceed 10,000,000 bytes.
	pub fn Append(&mut self, Content:&str) -> Result<(), String> {
		if (self.Buffer.len() + Content.len()) > MaxBufferSize {
			return Err(format!(
				"Buffer would exceed maximum size of {} bytes",
				MaxBufferSize
			));
		}

		let mut Out = Hosted::Text::Builder::Struct::New();

		Out.Text(&self.Buffer);

		Out.Text(Content);

		self.Buffer = Out.Finish();

		Ok(())
	}
}

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::MaxBufferSize::Const as MaxBufferSize;
