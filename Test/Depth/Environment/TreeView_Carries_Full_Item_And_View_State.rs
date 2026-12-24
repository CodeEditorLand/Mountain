//! # LibraryMountain::Test::Depth::Environment::TreeView_Carries_Full_Item_And_View_State: TreeView_Carries_Full_Item_And_View_State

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
	let Item = Read("../Common/Configuration/Source/Services/Surface/TreeView/DTO/Item.rs");

	Contains_All(
		&Item,
		"Common TreeView Item.rs",
		&["pub CheckboxState:Option<Value>"],
	);

	let ViewState =
		Read("Configuration/Source/ApplicationState/DTO/Surface/TreeViewStateDTO.rs");

	Contains_All(
		&ViewState,
		"TreeViewStateDTO.rs",
		&[
			"pub Title:Option<String>",
			"pub Description:Option<String>",
			"pub Message:Option<String>",
			"pub Badge:Option<String>",
		],
	);

	let Persistence = Read_Tree("Configuration/Source/Environment/Interface/TreeViewProvider");

	Contains_All(
		&Persistence,
		"StatePersistence.rs",
		&[
			"pub mod PersistTreeViewState",
			"pub mod RestoreTreeViewState",
			"TreeViewRestoreState",
		],
	);
}
