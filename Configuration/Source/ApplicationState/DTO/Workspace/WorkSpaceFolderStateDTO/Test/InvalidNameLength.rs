//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Test::InvalidNameLength: test_invalid_name_length

/// A folder name longer than 256 bytes is refused.
#[test]
fn test_invalid_name_length() {

	assert!(
		WorkSpaceFolderStateDTO::New(
			Url::parse("file:///workspace/project").unwrap(),

			"a".repeat(257),

			0
		)
		.is_err()
	);
}

use serde::{Deserialize, Serialize};

use url::Url;

use Common::Utility::URLSerializationHelper;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;
