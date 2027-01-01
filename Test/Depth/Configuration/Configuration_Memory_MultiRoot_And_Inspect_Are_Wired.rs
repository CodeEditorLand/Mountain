//! # LibraryMountain::Test::Depth::Configuration::Configuration_Memory_MultiRoot_And_Inspect_Are_Wired: Configuration_Memory_MultiRoot_And_Inspect_Are_Wired

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/ConfigurationProvider/Loading",
		),

		"Loading.rs",

		&[
			"GetMemoryConfiguration",

			"Runtime::Layers",

			"MergeSettingsTrees",

			"EffectiveConfigurationForRead",

			"LanguageIdentifiersFor",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue",
		),

		"UpdateValue.rs",

		&[
			"Target::Enum::Memory",

			"MemoryConfiguration",

			"Runtime::Update::Apply",

			"super::Loading::Fn",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/Environment/Workspace/ConfigurationProvider/InspectValue.rs",
		),

		"InspectValue.rs",

		&["Runtime::Inspect", "Runtime::Layers"],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/ConfigurationProvider/Runtime",
		),

		"Runtime.rs",

		&[
			"MemoryValue",

			"LanguageIdentifiers",

			"LanguageValueFor",

			"ForLanguage",

			"SelectLanguage",
		],
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Core/EnvironmentProvider"),

		"EnvironmentProvider.rs",

		&["EffectiveConfigurationForRead"],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),

		"DispatchMatch.rs",

		&["\"mountain_get_configuration\"", "EffectiveConfigurationForRead"],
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
