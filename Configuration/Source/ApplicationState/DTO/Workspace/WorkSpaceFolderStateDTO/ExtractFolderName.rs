//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::ExtractFolderName: ExtractFolderName

impl Struct {
	/// Extracts the folder name from a URI.
	pub(crate) fn ExtractFolderName(URI:&Url) -> String {
		URI.path_segments()
			.and_then(|Segments| Segments.last())
			.map(String::from)
			.unwrap_or_else(|| "Untitled".to_string())
	}
}

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct;
