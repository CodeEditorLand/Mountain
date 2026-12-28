//! # LibraryMountain::Test::Depth::Track::Comments_Trait_Callers_Reach_Reverse_Senders: Comments_Trait_Callers_Reach_Reverse_Senders

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
		),

		"MainThreadServices.rs",

		&[
			"SendCreateCommentThreadTemplate",

			"SendUpdateCommentThreadTemplate",

			"SendDeleteCommentThread",

			"SendSetActiveComment",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/CommentsProvider",
		),

		"CommentsProvider.rs",

		&[
			"pub async fn Fn(",

			"pub async fn Fn(",

			"pub async fn Fn(",

			"pub async fn Fn(",

			"pub async fn Fn(",

			"pub async fn Fn(",

			"ExtHostComments$provideCommentingRanges",

			"ExtHostComments$createCommentThreadTemplate",

			"ExtHostComments$updateCommentThreadTemplate",

			"ExtHostComments$deleteCommentThread",

			"ExtHostComments$setActiveComment",

			"ExtHostComments$toggleReaction",
		],
	);
}

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
