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
use crate::{OverrideMatrix, OverrideSurfaces};
use crate::Support::Digest::Fn as Digest;
use crate::Support::Expected_Provider::Fn as Expected_Provider;
use crate::Support::JSON::Fn as JSON;
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
