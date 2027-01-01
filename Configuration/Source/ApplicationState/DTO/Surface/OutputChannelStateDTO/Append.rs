//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Append: Append

impl SurfaceOutputChannelStateDTO {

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

		let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

		Out.Text(&self.Buffer);

		Out.Text(Content);

		self.Buffer = Out.Finish();

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::{
	SurfaceOutputChannelStateDTO,
	Support::MaxBufferSize::Const as MaxBufferSize,
};
