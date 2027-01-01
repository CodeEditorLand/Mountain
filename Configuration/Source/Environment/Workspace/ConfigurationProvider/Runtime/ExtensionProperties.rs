//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::ExtensionProperties: extension-contributed property schema and scope registry
//!
//! ## Contract
//!
//! - `Rows(Environment) -> Vec<Property>`: the typed `contributes.configuration`
//!   property rows declared by every scanned extension (`configuration` as a
//!   single object node or an array of nodes, each node's `properties` object),
//!   sorted by dotted configuration key. A later extension declaring the same
//!   key replaces the earlier row, matching the default fold order of
//!   `Runtime::ExtensionDefaults`.
//! - One row carries the JSON-schema metadata a property declares: `Type`,
//!   `Enum` (the allowed JSON values re-encoded as compact text so they
//!   compare with any decoded settings value), `Scope` (the manifest `scope`
//!   string) and `Description` (the localized `description`, falling back to
//!   `markdownDescription`). Fields are empty when the extension declares none.
//! - `Find(Environment, Key) -> Option<Property>` is the one lookup used by
//!   `Runtime::Validate` and the generated-model fallback; `ConfigurationScopes`
//!   projects every row to the upstream `IConfigurationInitData
//!   .configurationScopes` pair `[key, scope]` plus the upstream `launch` and
//!   `task` resource-scoped keys (`getScopes`), which is what the extension host
//!   reads to decide whether a key is window- or resource-scoped.
//! - `MUST NOT` re-parse a manifest: rows come from the one shared
//!   `Hosted::ExtensionManifest` snapshot on each scanned extension DTO and the
//!   generated built-in rows stay in `crate::Generated_ConfigurationModel`.
//!
//! ## Limits
//!
//! - The scope string is projected verbatim as the manifest declares it; no
//!   numeric `ConfigurationScope` enum is synthesized, so a manifest that
//!   declares an unknown scope string still projects that string.
//! - The host sends `configurationScopes` only in development builds upstream;
//!   Mountain projects the rows in every build so the extension host has one
//!   truthful source.

/// One extension-contributed configuration property row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Property {

	/// Dotted configuration key.
	pub(crate) Key:String,

	/// Declared JSON `type`, empty when absent.
	pub(crate) Type:String,

	/// Declared `enum` values re-encoded as compact JSON text, empty when absent.
	pub(crate) Enum:Vec<String>,

	/// Declared manifest `scope` string, empty when absent.
	pub(crate) Scope:String,

	/// Declared `description` (or `markdownDescription`), empty when absent.
	pub(crate) Description:String,
}

/// Stable order for `Contributes` map iteration: `serde_json::Map` is a
/// sorted map unless the `preserve_order` feature is enabled, so the node
/// order is read in sorted key order and never depends on insertion order.
fn Ordered_Properties(Node:&Value) -> Vec<(String, &Value)> {

	let Some(Properties) = Node.get("properties").and_then(Value::as_object)

	else {
		return Vec::new();
	};

	let mut Rows:Vec<(String, &Value)> = Properties
		.iter()
		.map(|(Key, Schema)| (Key.clone(), Schema))
		.collect();

	Rows.sort_by(|A, B| A.0.cmp(&B.0));

	Rows
}

/// Every scanned extension's declared configuration properties, sorted by key.
pub(crate) fn Rows(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Vec<Property> {

	let mut Registry:BBTreeMap<String, Property> = BBTreeMap::new();

	let Extensions = Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.GetAll();

	for (_, Extension) in Extensions {
		let Some(Contributes) = Extension.Contributes.as_ref() else {
			continue;
		};

		let mut Nodes:Vec<&Value> = Vec::new();

		match Contributes.get("configuration") {
			Some(Value::Array(Items)) => Nodes.extend(Items.iter()),

			Some(Node @ Value::Object(_)) => Nodes.push(Node),

			_ => {},
		}

		for Node in Nodes {
			for (Key, Schema) in Ordered_Properties(Node) {
				Registry.insert(Key.clone(), Property_Of(&Key, Schema));
			}
		}
	}

	Registry.values().cloned().collect()
}

/// The registered row for `Key` across every scanned extension.
pub(crate) fn Find(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,
) -> Option<Property> {

	Rows(Environment).into_iter().find(|Row| Row.Key == Key)
}

/// Every property row as an upstream `[key, scope]` pair, plus the upstream
/// `launch` and `task` resource-scoped keys (`getScopes` in
/// `platform/configuration/common/configurationRegistry.ts`).
pub(crate) fn ConfigurationScopes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Vec<(String, String)> {

	let mut Scopes:Vec<(String, String)> = Rows(Environment)
		.into_iter()
		.map(|Row| (Row.Key, Row.Scope))
		.collect();

	for Special in ["launch", "task"] {
		Scopes.push((Special.to_string(), String::from("resource")));
	}

	Scopes
}

/// Builds one property row from its manifest JSON-schema object.
fn Property_Of(Key:&str, Schema:&Value) -> Property {

	let Text = |Field:&str| -> String {
		Schema
			.get(Field)
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_default()
	};

	let Description = match Text("description") {
		Empty if Empty.is_empty() => Text("markdownDescription"),

		Declared => Declared,
	};

	let Enum = Schema
		.get("enum")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.map(|Allowed| Allowed.to_string())
				.collect()
		})
		.unwrap_or_default();

	Property {
		Key:Key.to_string(),

		Type:Text("type"),

		Enum,

		Scope:Text("scope"),

		Description,
	}
}

use bbtree::unsync::BBTreeMap;

use serde_json::Value;
