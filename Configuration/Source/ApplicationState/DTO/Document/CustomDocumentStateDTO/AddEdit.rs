//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::AddEdit: AddEdit

impl DocumentCustomDocumentStateDTO {

	/// Adds an edit entry to the edits map with bounds checking.
	///
	/// # Errors
	///
	/// Returns an error when the map already holds 1,000 entries.
	pub fn AddEdit(
		&mut self,

		EditID:u32,

		EditData:serde_json::Value,
	) -> Result<(), String> {
		if self.Edits.len() >= MaxEditsPerDocument {
			return Err(format!(
				"Maximum edit limit of {} reached for document",

				MaxEditsPerDocument
			));
		}

		self.Edits.insert(EditID, EditData);

		Ok(())
	}
}


use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::{
	MaxEditsPerDocument::Const as MaxEditsPerDocument,
	DocumentCustomDocumentStateDTO,
};
