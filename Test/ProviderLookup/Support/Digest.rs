//! # LibraryMountain::Test::ProviderLookup::Support::Digest: shared test helper

/// Lowercase SHA-256 of a file's bytes.
pub fn Fn(Path:&Path) -> String {

	Hosted::Digest::File::Fn(Path)
		.unwrap_or_else(|Error| panic!("digest {}: {Error}", Path.display()))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Common::LanguageFeature::Contract::DTO::ProviderType;

use serde_json::{Value, json};

use LibraryMountain::{
	Environment::Language::LanguageFeatureProvider::ProviderLookup,
	Generated,
};

use crate::{
	OverrideMatrix,
	OverrideSurfaces,
	Support::{
		Expected_Provider::Fn as Expected_Provider,
		JSON::Fn as JSON,
		MountainConfig::Fn as MountainConfig,
		ReceiptValue::Fn as ReceiptValue,
		WaterTarget::Fn as WaterTarget,
	},
};
