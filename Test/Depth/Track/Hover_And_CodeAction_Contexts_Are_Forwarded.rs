//! # LibraryMountain::Test::Depth::Track::Hover_And_CodeAction_Contexts_Are_Forwarded: Hover_And_CodeAction_Contexts_Are_Forwarded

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
	// Covers the live JSON-IPC Track path (`language:provideHover` /
	// `language:provideCodeActions` ->
	// `CreateEffectForRequest::LanguageFeatures`
	// -> `Environment::ProvideCodeActions`). The legacy typed gRPC
	// `CocoonService` Provider handlers were unreachable and are not what this
	// test reads.
	let LanguageFeatures = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/LanguageFeatures",
	);

	Contains_All(
		&LanguageFeatures,
		"LanguageFeatures.rs",
		&[
			"\"provideHover\"",
			"includeDeclaration",
			"verbosity",
			"\"provideCodeActions\"",
			"ProvideCodeActions(URI, Range, Context)",
		],
	);
}
