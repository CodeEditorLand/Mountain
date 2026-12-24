//! # LibraryMountain::Test::Depth::Environment::Notebook_Trait_Callers_Reach_Reverse_Routes: Notebook_Trait_Callers_Reach_Reverse_Routes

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
	let Trait = Read("../Common/Configuration/Source/Workbench/Notebook.rs");

	Contains_All(
		&Trait,
		"Common Notebook.rs",
		&[
			"async fn SearchInNotebooks",
			"async fn ExecuteCells",
			"async fn CancelCells",
		],
	);

	let Provider = Read("Configuration/Source/Environment/Core/NotebookProvider.rs");

	Contains_All(
		&Provider,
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
