//! # LibraryMountain::Test::ProviderLookup::Support::MountainConfig: shared test helper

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
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;

/// Root of Mountain's checked-in generated/override trees.
pub fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Configuration")
}
