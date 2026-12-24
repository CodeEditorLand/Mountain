//! # LibraryMountain::Test::Depth::Environment::Search_Regex_Captures_Are_Reported: Search_Regex_Captures_Are_Reported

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
	let Search = Read_Tree("Configuration/Source/Environment/Workspace/SearchProvider");

	Contains_All(
		&Search,
		"SearchProvider.rs",
		&[
			"pub mod CaptureGroup",
			"captures:Vec<CaptureGroup>",
			"CaptureCount",
			"new_captures()",
		],
	);
}
