//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::GetBufferSize: GetBufferSize

impl Struct {
	/// Returns the current buffer size in bytes.
	pub fn GetBufferSize(&self) -> usize { self.Buffer.len() }
}

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;
