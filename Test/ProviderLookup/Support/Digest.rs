//! # LibraryMountain::Test::ProviderLookup::Support::Digest: shared test helper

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
use crate::Support::Expected_Provider::Fn as Expected_Provider;
use crate::Support::JSON::Fn as JSON;
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;

/// Lowercase SHA-256 of a file's bytes.
pub fn Fn(Path:&Path) -> String {
	Hosted::Digest::File::Fn(Path)
		.unwrap_or_else(|Error| panic!("digest {}: {Error}", Path.display()))
}
