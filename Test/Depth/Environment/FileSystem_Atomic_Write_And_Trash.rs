//! # LibraryMountain::Test::Depth::Environment::FileSystem_Atomic_Write_And_Trash: FileSystem_Atomic_Write_And_Trash

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Contains_All::Fn as Contains_All;
use crate::Support::Read::Fn as Read;
use crate::Support::Root::Fn as Root;

#[test]
fn Fn() {
	let WriteOperations = Read_Tree("Configuration/Source/Environment/Workspace/FileSystemProvider/WriteOperations");

	Contains_All(
		&WriteOperations,
		"WriteOperations.rs",
		&["MoveItemToTrash", "tmp-", "WriteFileImpl", "DeleteImpl"],
	);

	let Bridge =
		Read_Tree("Configuration/Source/Environment/Workspace/FileSystemProvider/Bridge");

	Contains_All(&Bridge, "Bridge.rs", &["CapabilityTrash", "useTrash"]);
}
