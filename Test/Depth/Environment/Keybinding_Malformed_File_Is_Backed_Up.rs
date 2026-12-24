//! # LibraryMountain::Test::Depth::Environment::Keybinding_Malformed_File_Is_Backed_Up: Keybinding_Malformed_File_Is_Backed_Up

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
	let Keybinding =
		Read_Tree("Configuration/Source/Environment/Language/KeybindingProvider");

	Contains_All(
		&Keybinding,
		"KeybindingProvider.rs",
		&[
			"BackupPath",
			"A backup could not be saved",
			"\"keybindings-malformed\"",
		],
	);
}
