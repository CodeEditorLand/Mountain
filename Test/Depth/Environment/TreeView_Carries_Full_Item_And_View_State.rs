//! # LibraryMountain::Test::Depth::Environment::TreeView_Carries_Full_Item_And_View_State: TreeView_Carries_Full_Item_And_View_State

#[test]
fn Fn() {

	Contains_All(
		&Read(
			"../Common/Configuration/Source/Services/Surface/TreeView/DTO/Item.rs",
		),

		"Common TreeView Item.rs",

		&["pub CheckboxState:Option<Value>"],
	);

	Contains_All(
		&Read(
			"Configuration/Source/ApplicationState/DTO/Surface/TreeViewStateDTO.rs",
		),

		"TreeViewStateDTO.rs",

		&[
			"pub Title:Option<String>",

			"pub Description:Option<String>",

			"pub Message:Option<String>",

			"pub Badge:Option<String>",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Interface/TreeViewProvider",
		),

		"StatePersistence.rs",

		&[
			"pub mod PersistTreeViewState",

			"pub mod RestoreTreeViewState",

			"TreeViewRestoreState",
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
