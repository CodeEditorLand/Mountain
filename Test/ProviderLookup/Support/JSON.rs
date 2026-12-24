//! # LibraryMountain::Test::ProviderLookup::Support::JSON: shared test helper

/// Reads and parses a JSON file under `Target/`.
pub fn Fn(Relative:&str) -> Value {
	let Path = WaterTarget().join(Relative);

	Hosted::JSON::Read::Fn(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {Error}", Path.display()))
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
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;
