//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Runtime::Defaults: generated default resolution

/// Resolves the generated default configuration tree, building it once per
/// process and cloning it for each caller.
///
/// The tree is a pure function of the compile-time generated
/// `Land.ConfigurationModel/1` rows, so the startup configuration merge
/// (through `Runtime::ExtensionDefaults::Fn`, which overlays scanned extension
/// contributions on a clone) and every `inspect` read share one decoded tree
/// instead of re-decoding all 1,179 property defaults and 34
/// `configurationDefaults` rows each time.
///
/// # Errors
///
/// Returns `Error_Common::Enum::Unknown` when a generated default value is not
/// valid JSON (the generated artifact should never contain one).
pub(crate) fn Fn() -> Result<Value, Error_Common::ErrorCommon> {
	static Tree: OnceLock<Result<Value, Error_Common::ErrorCommon>> =
		OnceLock::new();

	Tree.get_or_init(Build).clone()
}

/// Builds the default configuration tree from the generated
/// `Land.ConfigurationModel/1` model (`crate::Generated_ConfigurationModel`).
///
/// Every `PROPERTIES` row carrying a canonical JSON `Default` is decoded and
/// inserted at its dotted key as nested objects, then every `DEFAULTS` row is
/// applied: a `[<language>]` row seeds its language block, while any other
/// key seeds that setting's default value.
fn Build() -> Result<Value, Error_Common::ErrorCommon> {
	let mut Default_Configuration = Map::new();

	for Property in crate::Generated_ConfigurationModel::PROPERTIES {
		let Some(Default_Text) = Property.Default else {
			continue;
		};

		let Default_Value = Decode(Property.Key, Default_Text)?;

		super::super::Loading::SetDottedValue(
			&mut Default_Configuration,
			Property.Key,
			Default_Value,
		);
	}

	for Row in crate::Generated_ConfigurationModel::DEFAULTS {
		let Row_Value = Decode(Row.Key, Row.Value)?;

		if !super::super::Loading::IsLanguageOverrideKey(Row.Key) {
			super::super::Loading::SetDottedValue(
				&mut Default_Configuration,
				Row.Key,
				Row_Value,
			);

			continue;
		}

		let Some(Row_Object) = Row_Value.as_object() else {
			return Err(Error_Common::ErrorCommon::Unknown {
				Description: format!(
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
				super::super::Loading::SetDottedValue(
					Block_Map,
					Dotted_Key,
					Entry_Value.clone(),
				);
			}
		}
	}

	Ok(Value::Object(Default_Configuration))
}

/// Resolves the generated default value of one property, or `None` when the
/// property is unknown or declares no default.
pub(crate) fn ResolveProperty(
	Key: &str,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	let Some(Row) = super::Property::Find(Key) else {
		return Ok(None);
	};

	let Some(Default_Text) = Row.Default else {
		return Ok(None);
	};

	Ok(Some(Decode(Row.Key, Default_Text)?))
}

/// Decodes one canonical JSON text carried by the generated model.
pub(crate) fn Decode(
	Key: &str,

	Text: &str,
) -> Result<Value, Error_Common::ErrorCommon> {
	serde_json::from_str(Text).map_err(|Why| {
		Error_Common::ErrorCommon::Unknown {
			Description: format!(
				"generated configuration default for {Key} is not valid JSON: {Why}"
			),
		}
	})
}

use std::sync::OnceLock;

use Common::Error::Common as Error_Common;
use serde_json::{Map, Value};
