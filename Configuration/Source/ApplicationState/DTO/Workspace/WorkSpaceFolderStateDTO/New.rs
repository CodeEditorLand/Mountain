//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::New: creates a new workspace folder state DTO, refusing an empty URI, overlong name or index >= 100

impl WorkspaceWorkSpaceFolderStateDTORowType {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when the URI is empty, the name exceeds 256 bytes, or
	/// the index is 100 or more.
	pub fn New(URI: Url, Name: String, Index: usize) -> Result<Self, String> {
		// Validate URI is not empty
		if URI.as_str().is_empty() {
			return Err("URI cannot be empty".to_string());
		}

		// Validate name length
		if Name.len() > MaxFolderNameLength {
			return Err(format!(
				"Folder name exceeds maximum length of {} bytes",
				MaxFolderNameLength
			));
		}

		// Validate index range
		if Index >= MaxWorkspaceFolders {
			return Err(format!(
				"Folder index {} exceeds maximum workspace folders count of {}",
				Index, MaxWorkspaceFolders
			));
		}

		Ok(Self { Index, Name, URI })
	}
}

use serde::{Deserialize, Serialize};
use url::Url;
use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::{
	Support::{
		MaxFolderNameLength::Const as MaxFolderNameLength,
		MaxWorkspaceFolders::Const as MaxWorkspaceFolders,
	},
	WorkspaceWorkSpaceFolderStateDTORowType,
};
