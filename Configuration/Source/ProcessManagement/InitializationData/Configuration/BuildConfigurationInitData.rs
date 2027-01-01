//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::BuildConfigurationInitData: configuration init payload
//!
//! ## Contract
//!
//! - `Fn(<Merged>, <User>, <Workspace>, <Folders>) -> Value`: builds the
//!   vanilla `IConfigurationInitData` payload from raw settings maps, using
//!   `Runtime::ModelOf::Fn` for each vanilla `ConfigurationModel`.
//! - Emits the six vanilla scopes (`defaults`, `policy`, `application`,
//!   `userLocal`, `userRemote`, `workspace`), `folders` pairs and
//!   `configurationScopes`.
//! - `configurationScopes` is the upstream `getScopes` projection of the
//!   scanned extensions' declared `contributes.configuration` scopes
//!   (`Runtime::ExtensionProperties::ConfigurationScopes`): `[key, scope]`
//!   pairs plus the upstream `launch`/`task` resource-scoped keys, which the
//!   extension host reads to apply the window/resource scope warnings and
//!   language-override handling. `ConfigurationData` overloads the
//!   configuration-free base form.
//!
//! ## Limits
//!
//! - Only `defaults`, `userLocal`, `workspace` and `folders` carry settings;
//!   the other scopes are empty models.

/// Builds the vanilla `IConfigurationInitData` payload from raw settings maps.
pub(crate) fn Fn(
	Merged: &Value,

	User: &Value,

	Workspace: &Value,

	Folders: &[(Value, Value)],
) -> Value {
	ConfigurationData(Merged, User, Workspace, Folders, &[])
}

/// Builds the vanilla `IConfigurationInitData` payload with the
/// `configurationScopes` extension-scope projection.
pub(crate) fn ConfigurationData(
	Merged: &Value,

	User: &Value,

	Workspace: &Value,

	Folders: &[(Value, Value)],

	Configuration_Scopes: &[(String, String)],
) -> Value {
	let Empty = || json!({ "contents": {}, "keys": [], "overrides": [] });

	let FoldersWire: Vec<Value> = Folders
		.iter()
		.map(|(URI, Settings)| {
			json!([
				URI,
				crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(
					Settings
				)
			])
		})
		.collect();

	json!({
		"application": Empty(),
		"configurationScopes": Configuration_Scopes
			.iter()
			.map(|(Key, Scope)| json!([Key, Scope]))
			.collect::<Vec<_>>(),
		"defaults": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(Merged),
		"folders": FoldersWire,
		"policy": Empty(),
		"userLocal": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(User),
		"userRemote": Empty(),
		"workspace": crate::Environment::ConfigurationProvider::Runtime::ModelOf::Fn(Workspace),
	})
}

use serde_json::{Value, json};
