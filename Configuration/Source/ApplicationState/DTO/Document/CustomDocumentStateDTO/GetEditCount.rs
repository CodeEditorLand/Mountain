//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::GetEditCount: GetEditCount

impl DocumentCustomDocumentStateDTO {

	/// Returns the count of edits tracked for this document.
	pub fn GetEditCount(&self) -> usize { self.Edits.len() }
}


use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO;
