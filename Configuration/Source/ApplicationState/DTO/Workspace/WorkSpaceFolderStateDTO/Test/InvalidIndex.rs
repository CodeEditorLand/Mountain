//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Test::InvalidIndex: test_invalid_index

/// A folder index of 100 is refused.
#[test]
fn test_invalid_index() {

	assert!(
		WorkSpaceFolderStateDTO::New(
			Url::parse("file:///workspace/project").unwrap(),

			"project".to_string(),

			100
		)
		.is_err()
	);
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;
