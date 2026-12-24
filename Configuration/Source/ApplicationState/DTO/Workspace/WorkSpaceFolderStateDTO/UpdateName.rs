//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::UpdateName: UpdateName

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxFolderNameLength::Const as MaxFolderNameLength;

impl Struct {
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
