//! # LibraryMountain::Test::Depth::Track::Snippet_Expansion_Supports_Variables: Snippet_Expansion_Supports_Variables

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
	let Editors = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors",
	);

	Contains_All(
		&Editors,
		"MainThreadEditors.rs",
		&[
			"pub mod SnippetContext;",
			"pub mod ExpandSnippetVariable;",
			"pub mod ExpandSnippetBraced;",
			"pub mod ExpandSnippet;",
			"pub mod TryInsertSnippet;",
		],
	);
}
