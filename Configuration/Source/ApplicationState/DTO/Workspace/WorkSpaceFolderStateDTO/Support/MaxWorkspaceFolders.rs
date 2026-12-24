//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Support::MaxWorkspaceFolders: MaxWorkspaceFolders

use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum number of folders in a workspace
pub(in super::super) const Const:usize = 100;
