//! # LibraryMountain::Test::ProviderLookup::Support::Expected_Provider: shared test helper

/// The provider a row resolves to: the authored override under
/// `Water_Override`, else the generated row.
pub fn Fn(Surface:&str, Generated:&'static str) -> &'static str {
	#[cfg(feature = "Water_Override")]
	if let Some(Row) =
		OverrideSurfaces::SURFACES.iter().find(|Row| Row.Surface == Surface)
	{
		return Row.Provider;
	}

	Generated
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
use crate::Support::JSON::Fn as JSON;
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;
