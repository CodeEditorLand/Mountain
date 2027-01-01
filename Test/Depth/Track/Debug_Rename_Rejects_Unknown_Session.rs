//! # LibraryMountain::Test::Depth::Track::Debug_Rename_Rejects_Unknown_Session: Debug_Rename_Rejects_Unknown_Session

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Debug",
		),

		"Debug.rs",

		&[
			"\"setDebugSessionName\"",

			"GetDebugSession(&SessionID)",

			"Unknown debug session",

			"$acceptDebugSessionNameChanged",
		],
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
