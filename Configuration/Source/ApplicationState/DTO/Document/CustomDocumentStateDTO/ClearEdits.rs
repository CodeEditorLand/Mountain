//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::ClearEdits: ClearEdits

impl DocumentCustomDocumentStateDTO {

	/// Clears all edit history for this document.
	pub fn ClearEdits(&mut self) { self.Edits.clear(); }
}


use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO;
