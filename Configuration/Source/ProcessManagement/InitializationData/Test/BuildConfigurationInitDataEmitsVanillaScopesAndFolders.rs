//! # LibraryMountain::ProcessManagement::InitializationData::Test::BuildConfigurationInitDataEmitsVanillaScopesAndFolders: the full payload has the six vanilla scopes, `folders` pairs and `configurationScopes`
//!
//! ## Contract
//!
//! - Proves the full payload has the six vanilla scopes, `folders` pairs and
//!   `configurationScopes`.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// The full payload has the six vanilla scopes, `folders` pairs and
/// `configurationScopes`.
#[test]
fn BuildConfigurationInitDataEmitsVanillaScopesAndFolders() {
	let Folders = vec![(
		json!({
			"authority": "",
			"fragment": "",
			"path": "/work",
			"query": "",
			"scheme": "file",
		}),
		json!({ "editor.tabSize": 2 }),
	)];

	let Data = BuildConfigurationInitData::Fn(
		&json!({ "editor.fontSize": 14 }),
		&json!({ "editor.wordWrap": "on" }),
		&json!({ "git.enabled": false }),
		&Folders,
	);

	for Scope in [
		"defaults",
		"policy",
		"application",
		"userLocal",
		"userRemote",
		"workspace",
	] {
		assert!(Data[Scope]["contents"].is_object(), "{}", Scope);

		assert!(Data[Scope]["keys"].is_array(), "{}", Scope);

		assert!(Data[Scope]["overrides"].is_array(), "{}", Scope);
	}

	assert_eq!(Data["defaults"]["contents"]["editor"]["fontSize"], json!(14));

	assert_eq!(
		Data["userLocal"]["contents"]["editor"]["wordWrap"],
		json!("on")
	);

	assert_eq!(Data["workspace"]["contents"]["git"]["enabled"], json!(false));

	assert_eq!(Data["policy"]["contents"], json!({}));

	assert_eq!(Data["application"]["contents"], json!({}));

	assert_eq!(Data["userRemote"]["contents"], json!({}));

	assert_eq!(Data["configurationScopes"], json!([]));

	assert_eq!(Data["folders"][0][0]["scheme"], json!("file"));

	assert_eq!(
		Data["folders"][0][1]["contents"]["editor"]["tabSize"],
		json!(2)
	);
}

use serde_json::json;

use crate::ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData;
