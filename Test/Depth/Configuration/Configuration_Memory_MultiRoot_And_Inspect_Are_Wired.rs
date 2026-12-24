//! # LibraryMountain::Test::Depth::Configuration::Configuration_Memory_MultiRoot_And_Inspect_Are_Wired: Configuration_Memory_MultiRoot_And_Inspect_Are_Wired

#[test]
fn Fn() {
	let Loading = Read_Tree("Configuration/Source/Environment/Workspace/ConfigurationProvider/Loading");

	Contains_All(
		&Loading,
		"Loading.rs",
		&[
			"GetMemoryConfiguration",
			"NormalizedMemory",
			"MergeSettingsTrees",
			"EffectiveConfigurationForRead",
			"LanguageIdentifiersFor",
		],
	);

	let UpdateValue = Read_Tree("Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue");

	Contains_All(
		&UpdateValue,
		"UpdateValue.rs",
		&[
			"Target::Enum::Memory",
			"MemoryConfiguration",
			"ApplySettingsWrite",
			"super::Loading::Fn",
		],
	);

	let InspectValue = Read("Configuration/Source/Environment/Workspace/ConfigurationProvider/InspectValue.rs");

	Contains_All(
		&InspectValue,
		"InspectValue.rs",
		&["MemoryValue", "LanguageIdentifiers", "LanguageValueFor"],
	);

	let EnvironmentProvider =
		Read_Tree("Configuration/Source/Environment/Core/EnvironmentProvider");

	Contains_All(
		&EnvironmentProvider,
		"EnvironmentProvider.rs",
		&["EffectiveConfigurationForRead"],
	);

	let DispatchMatch =
		Read_Tree("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["\"mountain_get_configuration\"", "EffectiveConfigurationForRead"],
	);
}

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
