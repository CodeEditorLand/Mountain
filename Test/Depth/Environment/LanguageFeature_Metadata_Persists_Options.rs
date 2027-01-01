//! # LibraryMountain::Test::Depth::Environment::LanguageFeature_Metadata_Persists_Options: LanguageFeature_Metadata_Persists_Options

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/LanguageFeatureProvider/Metadata",
		),

		"Metadata.rs",

		&[
			"CanonicalLegend",

			"NormalizeSemanticTokenReply",

			"RegistrationMetadata",

			"LegendOf",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/LanguageFeatureProvider",
		),

		"LanguageFeatureProvider.rs",

		&["Metadata::RegistrationMetadata"],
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
