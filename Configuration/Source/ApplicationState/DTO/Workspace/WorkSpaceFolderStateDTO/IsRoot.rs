//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::IsRoot: IsRoot

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct;

impl Struct {
	/// Checks if this is the root folder (index 0).
	pub fn IsRoot(&self) -> bool { self.Index == 0 }
}
