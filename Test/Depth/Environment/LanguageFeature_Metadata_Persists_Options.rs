//! # LibraryMountain::Test::Depth::Environment::LanguageFeature_Metadata_Persists_Options: LanguageFeature_Metadata_Persists_Options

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
	let Metadata = Read_Tree("Configuration/Source/Environment/Language/LanguageFeatureProvider/Metadata");

	Contains_All(
		&Metadata,
		"Metadata.rs",
		&[
			"CanonicalLegend",
			"NormalizeSemanticTokenReply",
			"RegistrationMetadata",
			"LegendOf",
		],
	);

	let Provider =
		Read_Tree("Configuration/Source/Environment/Language/LanguageFeatureProvider");

	Contains_All(
		&Provider,
		"LanguageFeatureProvider.rs",
		&["Metadata::RegistrationMetadata"],
	);
}
