//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::IsRoot: IsRoot

impl WorkspaceWorkSpaceFolderStateDTORowType {

	/// Checks if this is the root folder (index 0).
	pub fn IsRoot(&self) -> bool { self.Index == 0 }
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType;
