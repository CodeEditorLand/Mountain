//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxFolderNameLength: MaxFolderNameLength

/// Maximum folder name length
pub(crate) const Const:usize = 256;

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;
