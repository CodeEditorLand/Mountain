//! # LibraryMountain::Test::Depth::Track::Comments_Trait_Callers_Reach_Reverse_Senders: Comments_Trait_Callers_Reach_Reverse_Senders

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
	let Services = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
	);

	Contains_All(
		&Services,
		"MainThreadServices.rs",
		&[
			"SendCreateCommentThreadTemplate",
			"SendUpdateCommentThreadTemplate",
			"SendDeleteCommentThread",
			"SendSetActiveComment",
		],
	);

	let Comments = Read_Tree("Configuration/Source/Environment/Language/CommentsProvider");

	Contains_All(
		&Comments,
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
