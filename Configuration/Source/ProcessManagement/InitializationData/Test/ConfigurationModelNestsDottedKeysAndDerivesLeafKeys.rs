//! # LibraryMountain::ProcessManagement::InitializationData::Test::ConfigurationModelNestsDottedKeysAndDerivesLeafKeys: dotted top-level keys become the nested `contents` tree `ConfigurationModel.getValue` walks, and `keys` lists the flattened leaf paths
//!
//! ## Contract
//!
//! - Proves dotted top-level keys become the nested `contents` tree and `keys`
//!   lists the flattened leaf paths.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// Dotted top-level keys become the nested `contents` tree
/// `ConfigurationModel.getValue` walks, and `keys` lists the flattened
/// leaf paths.
#[test]
fn ConfigurationModelNestsDottedKeysAndDerivesLeafKeys() {
	let Model = ConfigurationModelOf::Fn(&json!({
		"editor.fontSize": 14,
		"files.exclude": { "**/.git": true },
		"git.enabled": true,
	}));

	assert_eq!(
		Model["contents"],
		json!({
			"editor": { "fontSize": 14 },
			"files": { "exclude": { "**/.git": true } },
			"git": { "enabled": true },
		})
	);

	let mut Keys: Vec<String> = Model["keys"]
		.as_array()
		.unwrap()
		.iter()
		.map(|Each| Each.as_str().unwrap().to_string())
		.collect();

	Keys.sort();

	assert_eq!(
		Keys,
		vec![
			"editor.fontSize".to_string(),
			"files.exclude.**/.git".to_string(),
			"git.enabled".to_string(),
		]
	);

	assert_eq!(Model["overrides"], json!([]));
}

use serde_json::json;

use crate::Environment::ConfigurationProvider::Runtime::ModelOf as ConfigurationModelOf;
