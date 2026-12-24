//! # LibraryMountain::Test::ProviderLookup::Resolution::Relay_Override_Dispatches_Through_Relay: Relay_Override_Dispatches_Through_Relay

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
use crate::Support::WaterTarget::Fn as WaterTarget;

/// Asserts a `Relay` override dispatches through the generic Cocoon relay.
#[cfg(feature = "Water_Override")]
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/chat/createChatParticipant";

	let Resolution = ProviderLookup::Resolution::ResolveRow::Fn(Surface).expect("override row");

	assert_eq!(Resolution.Provider, "Relay");

	assert_eq!(Resolution.State, "Override");

	let Body:Value = serde_json::from_str(
		&ProviderLookup::Native::Handle::Fn(Surface, "[]").expect("relay override"),
	)
	.expect("relay JSON");

	assert_eq!(Body["provider"], json!("Cocoon"));

	assert_eq!(Body["via"], json!("Vine"));

	assert_eq!(Body["target"], json!("cocoon-main"));

	assert_eq!(Body["surface"], json!(Surface));
}
