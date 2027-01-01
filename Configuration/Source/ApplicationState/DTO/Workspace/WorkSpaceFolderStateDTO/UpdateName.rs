//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::UpdateName: UpdateName

impl WorkspaceWorkSpaceFolderStateDTORowType {

	/// Updates the name with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Name` exceeds 256 bytes.
	pub fn UpdateName(&mut self, Name:String) -> Result<(), String> {
		if Name.len() > MaxFolderNameLength {
			return Err(format!(
				"Folder name exceeds maximum length of {} bytes",

				MaxFolderNameLength
			));
		}

		self.Name = Name;

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::{
	WorkspaceWorkSpaceFolderStateDTORowType,
	Support::MaxFolderNameLength::Const as MaxFolderNameLength,
};
