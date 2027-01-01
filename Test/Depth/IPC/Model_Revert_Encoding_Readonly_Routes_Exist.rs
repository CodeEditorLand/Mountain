//! # LibraryMountain::Test::Depth::IPC::Model_Revert_Encoding_Readonly_Routes_Exist: Model_Revert_Encoding_Readonly_Routes_Exist

#[test]
fn Fn() {

	Contains_All(
		&Read(
			"Configuration/Source/IPC/WindServiceHandlers/Editor/Model/ModelRouter.rs",
		),

		"ModelRouter.rs",

		&["Model_Revert", "Model_Set_Encoding", "Model_Set_Readonly"],
	);

	Contains_All(
		&Read("../Wind/Source/IPC/Channel.Table.ts"),

		"Wind Channel.Table.ts",

		&["model:revert", "model:setEncoding", "model:setReadonly"],
	);

	Contains_All(
		&Read("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),

		"DispatchMatch.rs",

		&["starts_with(\"model:\")", "Model::ModelRouter::route"],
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
