//! # LibraryMountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::IsDeletion: IsDeletion

impl Struct {
	/// Checks if this is a deletion operation (empty text).
	pub fn IsDeletion(&self) -> bool { self.Text.is_empty() }
}

use serde::Deserialize;
use crate::ApplicationState::DTO::Document::RPCRangeDTO::Struct as RPCRangeDTO;
use crate::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct;
