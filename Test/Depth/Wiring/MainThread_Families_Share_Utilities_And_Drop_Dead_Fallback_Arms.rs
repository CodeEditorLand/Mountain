//! # LibraryMountain::Test::Depth::Wiring::MainThread_Families_Share_Utilities_And_Drop_Dead_Fallback_Arms: MainThread_Families_Share_Utilities_And_Drop_Dead_Fallback_Arms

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
	let Utilities = Read_Tree("Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/Utilities");

	Contains_All(
		&Utilities,
		"MainThread/Utilities.rs",
		&[
			"pub mod KeyText;",
			"pub mod KeyAt;",
			"pub mod ValueAt;",
			"pub mod NowMillis;",
			"pub mod HandleValue;",
			"pub async fn Fn(",
		],
	);

	for Name in [
		"MainThreadChat",
		"MainThreadLanguageModels",
		"MainThreadNotebooks",
		"MainThreadTesting",
		"MainThreadServices",
	] {
		let Source = Read_Tree(&format!(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/{Name}"
		));

		assert!(
			Source.contains("Utilities::"),
			"{Name}: imports the shared MainThread helpers"
		);

		for Helper in
			["fn KeyText(", "fn KeyAt(", "fn ValueAt(", "fn NowMillis("]
		{
			assert!(
				!Source.contains(Helper),
				"{Name}: local {Helper} duplicate must be gone"
			);
		}
	}

	let Chat = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadChat",
	);

	assert!(!Chat.contains("fn HandleValue("));

	let Testing = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadTesting",
	);

	assert!(!Testing.contains("fn RunStatusFromResults("));

	assert!(Testing.contains("RunStatusFromResults,"));

	let TestProvider = Read_Tree("Configuration/Source/Environment/Runtime/TestProvider");

	assert!(TestProvider.contains("pub fn Fn("));

	let Services = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
	);

	assert!(!Services.contains("fn EmitCommentsChanged("));

	assert!(
		Services.contains("Environment::CommentsProvider::Emit::EmitCommentsChanged")
	);

	let Auth = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication",
	);

	assert!(!Auth.contains("fn SessionKey("));

	assert!(Auth.contains("Environment::AuthenticationProvider::SessionKey"));

	let AuthProvider =
		Read_Tree("Configuration/Source/Environment/Language/AuthenticationProvider");

	assert!(AuthProvider.contains("pub(crate) fn Fn("));

	let MainThread = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/CreateEffect",
	);

	for Owned in [
		"\"registerAgent\"",
		"\"tryCreateNotebook\"",
		"\"registerTestController\"",
		"\"registerLanguageModelProvider\"",
		"\"registerCommentController\"",
		"\"updateCommentThread\"",
		"\"publishTestRunProfile\"",
		"\"registerNotebookSerializer\"",
		"\"provideCustomAgents\"",
	] {
		assert!(
			!MainThread.contains(Owned),
			"MainThread.rs: family-owned arm {Owned} must not be duplicated"
		);
	}
}
