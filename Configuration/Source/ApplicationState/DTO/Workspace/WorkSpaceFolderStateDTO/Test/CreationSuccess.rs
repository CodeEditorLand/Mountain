//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Test::CreationSuccess: test_creation_success

/// Creating a folder DTO with a valid URI, short name and index 0 succeeds.
#[test]
fn test_creation_success() {

	let URI = Url::parse("file:///workspace/project").unwrap();

	let dto =
		WorkSpaceFolderStateDTO::New(URI.clone(), "project".to_string(), 0);

	assert!(dto.is_ok());

	assert_eq!(dto.unwrap().Name, "project");
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;
