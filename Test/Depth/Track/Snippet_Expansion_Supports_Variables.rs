//! # LibraryMountain::Test::Depth::Track::Snippet_Expansion_Supports_Variables: Snippet_Expansion_Supports_Variables

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors",
		),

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
