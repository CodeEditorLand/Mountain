//! # LibraryMountain::Test::Depth::Track::Comments_Trait_Callers_Reach_Reverse_Senders: Comments_Trait_Callers_Reach_Reverse_Senders

#[test]
fn Fn() {

	assert!(
		!Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
		)
		.contains("SendCreateCommentThreadTemplate"),

		"stock renderer owns the comment controller arms; the refused MainThread comment arms are gone"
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
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
