//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxFolderNameLength: MaxFolderNameLength

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum folder name length
pub(in super::super) const Const:usize = 256;
