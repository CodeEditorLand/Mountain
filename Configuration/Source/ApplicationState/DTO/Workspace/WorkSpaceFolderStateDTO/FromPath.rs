//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::FromPath: FromPath

impl WorkspaceWorkSpaceFolderStateDTORowType {

	/// Creates a new instance from a folder URL string.
	///
	/// # Errors
	///
	/// Returns an error when the URL cannot be parsed, does not denote a
	/// directory, or fails `New` validation.
	pub fn FromPath(FolderPath:&str, Index:usize) -> Result<Self, String> {
		let URI = M!(Url::parse(FolderPath) |> Context("Invalid folder path"))?;

		// Check if the URI represents a directory by checking if it ends with a
		// slash or if the file path exists and is a directory
		let IsDirectory = URI.path().ends_with('/')

			|| (URI.scheme() == "file"
				&& URI.to_file_path().map_or(false, |p| p.is_dir()));

		M!(Guard(
			IsDirectory,

			"URI does not represent a directory".to_string()
		));

		let Name = Self::ExtractFolderName(&URI);

		Self::New(URI, Name, Index)
	}
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType;
