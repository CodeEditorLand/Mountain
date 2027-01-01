//! # LibraryMountain::Test::Depth::Support::Read: shared test helper

/// Reads one repository file relative to the Mountain crate root.
pub fn Fn(Relative:&str) -> String {

	let Path = Root().join(Relative);

	std::fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {Error}", Path.display()))
}

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
