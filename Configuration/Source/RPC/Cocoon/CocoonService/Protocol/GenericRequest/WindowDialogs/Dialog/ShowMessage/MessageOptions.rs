//! # WindowDialogs::Dialog::ShowMessage::MessageOptions: provider options builder

/// Builds the provider options object from the offered actions and the
/// ext-host message options.
///
/// Returns `None` when neither actions nor options are present.
pub(crate) fn Fn(Items:&[Value], Source:Option<&Value>) -> Option<Value> {

	let mut Map = serde_json::Map::new();

	if !Items.is_empty() {
		Map.insert(
			"actions".to_string(),

			json!(super::ActionTitles::Fn(Items)),
		);
	}

	if let Some(Source) = Source.and_then(Value::as_object) {
		for Key in [
			"detail",

			"modal",

			"title",

			"source",

			"useCustom",

			"notificationId",
		] {
			if let Some(Value) = Source.get(Key) {
				if !Value.is_null() {
					Map.insert(Key.to_string(), Value.clone());
				}
			}
		}
	}

	match Map.is_empty() {
		true => None,

		false => Some(Value::Object(Map)),
	}
}

use serde_json::{Value, json};
