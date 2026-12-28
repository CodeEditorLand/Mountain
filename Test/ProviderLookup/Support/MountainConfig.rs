//! # LibraryMountain::Test::ProviderLookup::Support::MountainConfig: shared test helper

/// Root of Mountain's checked-in generated/override trees.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Configuration")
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
		ReceiptValue::Fn as ReceiptValue,
		WaterTarget::Fn as WaterTarget,
	},
};
