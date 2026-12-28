//! # LibraryMountain::Test::ProviderLookup::Support::WaterTarget: shared test helper

/// Root of the sibling Water `Target/` receipt directory.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Water")
		.join("Target")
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
		Digest::Fn as Digest,
		Expected_Provider::Fn as Expected_Provider,
		JSON::Fn as JSON,
		MountainConfig::Fn as MountainConfig,
		ReceiptValue::Fn as ReceiptValue,
	},
};
