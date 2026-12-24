//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::GetBufferSize: GetBufferSize

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;

impl Struct {
	/// Returns the current buffer size in bytes.
	pub fn GetBufferSize(&self) -> usize { self.Buffer.len() }
}
