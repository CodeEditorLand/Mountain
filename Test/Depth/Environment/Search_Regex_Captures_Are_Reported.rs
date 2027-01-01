//! # LibraryMountain::Test::Depth::Environment::Search_Regex_Captures_Are_Reported: Search_Regex_Captures_Are_Reported

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Workspace/SearchProvider"),

		"SearchProvider.rs",

		&[
			"pub mod CaptureGroup",

			"captures:Vec<CaptureGroup>",

			"CaptureCount",

			"new_captures()",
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
