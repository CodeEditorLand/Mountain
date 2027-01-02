//! # LibraryMountain::ProcessManagement::InitializationData::Test::SettingsCacheLayersMatchRawConfigurationInitData: normalized settings layers read through the shared cache produce the same configuration init payload as raw settings values
//!
//! ## Contract
//!
//! - Proves the `ConfigurationModel` payload built from the normalized layers
//!   returned by `ReadAndParseConfigurationFile`/`SettingsFileCache` equals the
//!   payload built from the raw settings values, and that non-object layers
//!   still yield empty models.
//!
//! ## Limits
//!
//! - Test-only leaf; pure payload parity, no file or environment IO.

/// Normalized settings layers read through the shared cache produce the same
/// configuration init payload as raw settings values.
#[test]
fn SettingsCacheLayersMatchRawConfigurationInitData() {
	let Merged = json!({
		"[rust]": { "editor.tabSize": 2 },
		"editor.fontSize": 14,
		"workbench.colorTheme": "Dark",
	});

	let User = json!({
		"[rust]": { "editor.tabSize": 4 },
		"editor.fontSize": 15,
		"editor.wordWrap": "on",
		"files.exclude": { "**/*.js": true },
	});

	let Workspace = json!({
		"editor.tabSize": 2,
		"git.enabled": false,
	});

	let FolderURI = json!({
		"authority": "",
		"fragment": "",
		"path": "/work",
		"query": "",
		"scheme": "file",
	});

	let FolderSettings = json!({
		"[typescript][javascript]": { "editor.fontSize": 16 },
		"editor.tabSize": 8,
	});

	let RawFolders = vec![(FolderURI.clone(), FolderSettings.clone())];

	let Raw =
		BuildConfigurationInitData::Fn(&Merged, &User, &Workspace, &RawFolders);

	let CachedFolders = vec![(FolderURI, NormalizeLayer(&FolderSettings))];

	let Cached = BuildConfigurationInitData::Fn(
		&NormalizeLayer(&Merged),
		&NormalizeLayer(&User),
		&NormalizeLayer(&Workspace),
		&CachedFolders,
	);

	assert_eq!(
		Raw, Cached,
		"cached normalized layers must produce the same init payload as raw \
		 layers"
	);

	assert_eq!(Raw["defaults"]["contents"]["editor"]["fontSize"], json!(14));

	assert_eq!(Raw["userLocal"]["contents"]["editor"]["wordWrap"], json!("on"));

	assert_eq!(
		Raw["userLocal"]["contents"]["files"]["exclude"]["**/*.js"],
		json!(true)
	);

	assert_eq!(
		Raw["userLocal"]["contents"]["[rust]"]["editor"]["tabSize"],
		json!(4)
	);

	assert_eq!(Raw["workspace"]["contents"]["git"]["enabled"], json!(false));

	assert_eq!(Raw["folders"][0][1]["contents"]["editor"]["tabSize"], json!(8));

	assert_eq!(
		Raw["folders"][0][1]["contents"]["[typescript][javascript]"]["editor"]
			["fontSize"],
		json!(16)
	);

	assert!(
		Raw["userLocal"]["contents"].get("editor.fontSize").is_none(),
		"dotted keys must not survive into the ConfigurationModel contents"
	);
}

/// Non-object settings layers still normalize to the empty model.
#[test]
fn NonObjectSettingsLayersYieldEmptyModels() {
	let Empty = json!({ "contents": {}, "keys": [], "overrides": [] });

	let Data = BuildConfigurationInitData::Fn(
		&Value::Null,
		&json!("not-an-object"),
		&json!([1, 2]),
		&[(json!({ "path": "/work", "scheme": "file" }), json!(false))],
	);

	assert_eq!(Data["defaults"], Empty);

	assert_eq!(Data["userLocal"], Empty);

	assert_eq!(Data["workspace"], Empty);

	assert_eq!(Data["folders"][0][1], Empty);
}

/// Mirrors the cache owner's object filter and normalization of one layer.
fn NormalizeLayer(Raw: &Value) -> Value {
	match Raw.as_object() {
		Some(Object) => Value::Object(NormalizeSettingsTree(Object)),

		None => Value::Object(Map::new()),
	}
}

use serde_json::{Map, Value, json};

use crate::{
	Environment::ConfigurationProvider::Loading::NormalizeSettingsTree,
	ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData,
};
