//! # LibraryMountain::Test::Depth::Environment::FileSystem_Atomic_Write_And_Trash: FileSystem_Atomic_Write_And_Trash

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/FileSystemProvider/WriteOperations",
		),

		"WriteOperations.rs",

		&["MoveItemToTrash", "tmp-", "WriteFileImpl", "DeleteImpl"],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/FileSystemProvider/Bridge",
		),

		"Bridge.rs",

		&["CapabilityTrash", "useTrash"],
	);
}

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
