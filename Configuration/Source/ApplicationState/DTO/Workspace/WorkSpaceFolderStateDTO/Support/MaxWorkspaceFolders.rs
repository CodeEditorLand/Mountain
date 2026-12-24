//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxWorkspaceFolders: MaxWorkspaceFolders

/// Maximum number of folders in a workspace
pub(crate) const Const:usize = 100;

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
