//! # LibraryMountain::Test::Depth::Environment::Keybinding_Malformed_File_Is_Backed_Up: Keybinding_Malformed_File_Is_Backed_Up

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/KeybindingProvider",
		),

		"KeybindingProvider.rs",

		&[
			"BackupPath",

			"A backup could not be saved",

			"\"keybindings-malformed\"",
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
