//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Load::CollectDefaultConfigurations: leaf

/// Builds the default configuration tree from the generated
/// `Land.ConfigurationModel/1` model (`crate::Generated_ConfigurationModel`)
/// instead of walking scanned extension manifests at runtime.
///
/// Every `PROPERTIES` row carrying a canonical JSON `Default` is decoded and
/// inserted at its dotted key as nested objects, then every `DEFAULTS` row is
/// applied: a `[<language>]` row seeds its language block, while any other
/// key seeds that setting's default value. The result is the base layer merged
/// below user, workspace, folder and memory settings by `Loading::Load::Fn`
/// and the default layer inspected by `InspectConfigurationValue`.
///
/// # Errors
///
/// Returns `Error_Common::Enum::Unknown` when a generated default value is not
/// valid JSON (the generated artifact should never contain one).
pub(crate) fn Fn() -> Result<Value, Error_Common::Enum> {
	let mut Default_Configuration = Map::new();

	for Property in crate::Generated_ConfigurationModel::PROPERTIES {
		let Some(Default_Text) = Property.Default else {
			continue;
		};

		let Default_Value = Decode_Default(Property.Key, Default_Text)?;

		InsertDottedDefault(
			&mut Default_Configuration,
			Property.Key,
			Default_Value,
		);
	}

	for Row in crate::Generated_ConfigurationModel::DEFAULTS {
		let Row_Value = Decode_Default(Row.Key, Row.Value)?;

		if !IsLanguageOverrideKey(Row.Key) {
			InsertDottedDefault(&mut Default_Configuration, Row.Key, Row_Value);

			continue;
		}

		let Some(Row_Object) = Row_Value.as_object() else {
			return Err(Error_Common::Enum::Unknown {
				Description:format!(
					"generated configurationDefaults row {} from {} is not a \
					 JSON object",
					Row.Key, Row.Extension
				),
			});
		};

		let Block = Default_Configuration
			.entry(Row.Key.to_string())
			.or_insert_with(|| Value::Object(Map::new()));

		if !Block.is_object() {
			*Block = Value::Object(Map::new());
		}

		if let Some(Block_Map) = Block.as_object_mut() {
			for (Dotted_Key, Entry_Value) in Row_Object {
				InsertDottedDefault(Block_Map, Dotted_Key, Entry_Value.clone());
			}
		}
	}

	Ok(Value::Object(Default_Configuration))
}

/// Decodes one canonical JSON text carried by the generated model.
fn Decode_Default(Key:&str, Text:&str) -> Result<Value, Error_Common::Enum> {
	serde_json::from_str(Text).map_err(|Why| {
		Error_Common::Enum::Unknown {
			Description:format!(
				"generated configuration default for {Key} is not valid JSON: {Why}"
			),
		}
	})
}

use Common::Error::Common as Error_Common;
use serde_json::{Map, Value};

use super::{
	super::IsLanguageOverrideKey,
	InsertDottedDefault::Fn as InsertDottedDefault,
};
