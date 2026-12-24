//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::New: New

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxFolderNameLength::Const as MaxFolderNameLength;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxWorkspaceFolders::Const as MaxWorkspaceFolders;

impl Struct {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when the URI is empty, the name exceeds 256 bytes, or
	/// the index is 100 or more.
	pub fn New(URI:Url, Name:String, Index:usize) -> Result<Self, String> {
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
