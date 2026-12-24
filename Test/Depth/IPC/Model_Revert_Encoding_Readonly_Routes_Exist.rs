//! # LibraryMountain::Test::Depth::IPC::Model_Revert_Encoding_Readonly_Routes_Exist: Model_Revert_Encoding_Readonly_Routes_Exist

#[test]
fn Fn() {
	let ModelRouter = Read("Configuration/Source/IPC/WindServiceHandlers/Editor/Model/ModelRouter.rs");

	Contains_All(
		&ModelRouter,
		"ModelRouter.rs",
		&["Model_Revert", "Model_Set_Encoding", "Model_Set_Readonly"],
	);

	let WindChannel = Read("../Wind/Source/IPC/Channel.ts");

	Contains_All(
		&WindChannel,
		"Wind Channel.ts",
		&["model:revert", "model:setEncoding", "model:setReadonly"],
	);

	let CommonChannel = Read("../Common/Configuration/Source/Workbench/IPC/Channel.rs");

	Contains_All(
		&CommonChannel,
		"Common Channel.rs",
		&[
			"ModelRevert",
			"ModelSetEncoding",
			"ModelSetReadonly",
			"model:revert",
			"model:setEncoding",
			"model:setReadonly",
		],
	);

	let DispatchMatch =
		Read_Tree("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["starts_with(\"model:\")", "Model::ModelRouter::route"],
	);
}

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
