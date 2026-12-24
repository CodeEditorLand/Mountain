//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::GetDisplayName: GetDisplayName

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct;

impl Struct {
	/// Gets the folder name as a human-readable string.
	/// Returns the name if present, otherwise extracts from URI.
	pub fn GetDisplayName(&self) -> String {
		if !self.Name.is_empty() {
			self.Name.clone()
		} else {
			// Extract folder name from URI
			self.URI
				.path_segments()
				.and_then(|Segments| Segments.last())
				.unwrap_or("Untitled")
				.to_string()
		}
	}
}
