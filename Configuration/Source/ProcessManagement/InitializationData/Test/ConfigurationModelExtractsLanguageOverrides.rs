//! # LibraryMountain::ProcessManagement::InitializationData::Test::ConfigurationModelExtractsLanguageOverrides: `[<language>]` blocks stay in `contents` (nested) and produce a vanilla override entry with `identifiers`, `keys` and `contents`
//!
//! ## Contract
//!
//! - Proves `[<language>]` blocks stay in `contents` (nested) and produce a
//!   vanilla override entry with `identifiers`, `keys` and `contents`.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// `[<language>]` blocks stay in `contents` (nested) and produce a vanilla
/// override entry with `identifiers`, `keys` and `contents`.
#[test]
fn ConfigurationModelExtractsLanguageOverrides() {
	let Model = ConfigurationModelOf::Fn(&json!({
		"[javascript][typescript]": { "editor.tabSize": 4 },
		"[typescript]": { "editor.tabSize": 2 },
		"editor.tabSize": 8,
	}));

	assert_eq!(
		Model["contents"]["[typescript]"],
		json!({ "editor": { "tabSize": 2 } })
	);

	assert_eq!(Model["contents"]["editor"]["tabSize"], json!(8));

	let Overrides = Model["overrides"].as_array().unwrap();

	assert_eq!(Overrides.len(), 2);

	let Single = Overrides
		.iter()
		.find(|Each| Each["identifiers"] == json!(["typescript"]))
		.expect("typescript override");

	assert_eq!(Single["keys"], json!(["editor.tabSize"]));

	assert_eq!(Single["contents"], json!({ "editor": { "tabSize": 2 } }));

	assert_eq!(
		Overrides
			.iter()
			.find(|Each| {
				Each["identifiers"] == json!(["javascript", "typescript"])
			})
			.expect("combined override")["contents"],
		json!({ "editor": { "tabSize": 4 } })
	);
}

use serde_json::json;

use crate::Environment::ConfigurationProvider::Runtime::ModelOf as ConfigurationModelOf;
