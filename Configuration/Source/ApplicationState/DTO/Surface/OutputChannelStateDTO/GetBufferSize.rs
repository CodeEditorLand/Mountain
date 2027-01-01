//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::GetBufferSize: GetBufferSize

impl SurfaceOutputChannelStateDTO {

	/// Returns the current buffer size in bytes.
	pub fn GetBufferSize(&self) -> usize { self.Buffer.len() }
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO;
