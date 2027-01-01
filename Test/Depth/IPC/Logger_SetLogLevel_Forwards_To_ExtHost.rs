//! # LibraryMountain::Test::Depth::IPC::Logger_SetLogLevel_Forwards_To_ExtHost: Logger_SetLogLevel_Forwards_To_ExtHost

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),

		"DispatchMatch.rs",

		&["\"logger:setLogLevel\"", "ExtHostLoggerService$setLogLevel"],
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
