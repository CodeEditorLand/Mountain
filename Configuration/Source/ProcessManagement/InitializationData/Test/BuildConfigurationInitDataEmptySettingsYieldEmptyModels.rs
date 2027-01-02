//! # LibraryMountain::ProcessManagement::InitializationData::Test::BuildConfigurationInitDataEmptySettingsYieldEmptyModels: empty/missing settings yield empty models rather than missing scopes
//!
//! ## Contract
//!
//! - Proves empty/missing settings yield empty models rather than missing
//!   scopes.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// Empty/missing settings yield empty models rather than missing scopes.
#[test]
fn BuildConfigurationInitDataEmptySettingsYieldEmptyModels() {
	let Data = BuildConfigurationInitData::Fn(
		&Value::Null,
		&Value::Object(serde_json::Map::new()),
		&Value::Null,
		&[],
	);

	assert_eq!(
		Data["defaults"],
		json!({ "contents": {}, "keys": [], "overrides": [] })
	);

	assert_eq!(
		Data["userLocal"],
		json!({ "contents": {}, "keys": [], "overrides": [] })
	);

	assert_eq!(
		Data["workspace"],
		json!({ "contents": {}, "keys": [], "overrides": [] })
	);

	assert_eq!(Data["folders"], json!([]));

	assert_eq!(Data["configurationScopes"], json!([]));
}

use serde_json::{Value, json};

use crate::ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData;
