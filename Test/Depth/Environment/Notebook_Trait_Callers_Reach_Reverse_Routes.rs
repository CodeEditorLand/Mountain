//! # LibraryMountain::Test::Depth::Environment::Notebook_Trait_Callers_Reach_Reverse_Routes: Notebook_Trait_Callers_Reach_Reverse_Routes

#[test]
fn Fn() {

	Contains_All(
		&Read("../Common/Configuration/Source/Workbench/Notebook.rs"),

		"Common Notebook.rs",

		&[
			"async fn SearchInNotebooks",

			"async fn ExecuteCells",

			"async fn CancelCells",
		],
	);

	Contains_All(
		&Read("Configuration/Source/Environment/Core/NotebookProvider.rs"),

		"NotebookProvider.rs",

		&[
			"async fn SearchInNotebooks",

			"async fn ExecuteCells",

			"async fn CancelCells",

			"ExtHostNotebook$searchInNotebooks",

			"ExtHostNotebookKernels$executeCells",

			"ExtHostNotebookKernels$cancelCells",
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
