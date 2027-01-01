//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::ExtensionDefaults: extension-contributed default configuration

/// Folds the scanned extensions' `contributes.configuration` property defaults
/// and `contributes.configurationDefaults` rows onto the generated built-in
/// default tree (`Runtime::Defaults::Fn`).
///
/// Rows come from the one shared `Hosted::ExtensionManifest` typed manifest
/// snapshot carried on each scanned extension DTO (`Contributes`), so no second
/// manifest parse happens and no separate extension fact table is consulted.
/// Extensions apply in identifier order; a later extension's default for the
/// same dotted key wins. `configuration` may be a node or an array of nodes;
/// only properties carrying a `default` seed a default value. Property metadata
/// (description/type/enum/scope) for extension keys lives in the sibling
/// `Runtime::ExtensionProperties` registry; built-in rows stay in the generated
/// `Land.ConfigurationModel/1`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::Unknown` when the generated built-in default
/// tree cannot be decoded.
pub(crate) fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Result<Value, Error_Common::ErrorCommon> {

	let mut Tree = match super::Defaults::Fn()? {
		Value::Object(Map) => Map,

		_ => Map::new(),
	};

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
			let Some(Properties) =
				Node.get("properties").and_then(Value::as_object)

			else {
				continue;
			};

			for (Key, Property) in Properties {
				if let Some(Default) = Property.get("default") {
					super::super::Loading::SetDottedValue(
						&mut Tree,

						Key,

						Default.clone(),
					);
				}
			}
		}

		let Some(Defaults) = Contributes
			.get("configurationDefaults")
			.and_then(Value::as_object)

		else {
			continue;
		};

		for (Key, Default) in Defaults {
			if !super::super::Loading::IsLanguageOverrideKey(Key) {
				super::super::Loading::SetDottedValue(
					&mut Tree,

					Key,

					Default.clone(),
				);

				continue;
			}

			let Some(Block) = Default.as_object() else {
				continue;
			};

			let Existing = Tree
				.entry(Key.clone())
				.or_insert_with(|| Value::Object(Map::new()));

			if !Existing.is_object() {
				*Existing = Value::Object(Map::new());
			}

			if let Some(Block_Map) = Existing.as_object_mut() {
				for (Dotted_Key, Entry_Value) in Block {
					super::super::Loading::SetDottedValue(
						Block_Map,

						Dotted_Key,

						Entry_Value.clone(),
					);
				}
			}
		}
	}

	Ok(Value::Object(Tree))
}

use Common::Error::Common as Error_Common;

use serde_json::{Map, Value};
