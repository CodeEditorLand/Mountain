//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::PromptFiles::NormalizePromptResource: prompt-file DTO normalizer

/// Normalizes one prompt-file resource returned by the ext host into the
/// `Chat.*` DTO shape, filling the fields the ext-host provider does not send
/// (`source`, `extensionId`, `sessionTypes`, ...) with deterministic defaults.
pub(in super::super) fn Fn(
	Item:&Value,

	Type:&str,

	ExtensionID:&Value,
) -> Value {

	let mut Record = Item.clone();

	let ExtensionText = match ExtensionID {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.map(str::to_string)
		},

		_ => None,
	};

	if let Some(Object) = Record.as_object_mut() {
		Object
			.entry("source".to_string())
			.or_insert_with(|| json!("extension"));

		if let Some(Text) = ExtensionText {
			Object
				.entry("extensionId".to_string())
				.or_insert_with(|| json!(Text));
		}

		match Type {
			"agent" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));

				Object.entry("tools".to_string()).or_insert_with(|| json!([]));

				Object.entry("model".to_string()).or_insert_with(|| json!([]));

				Object
					.entry("userInvocable".to_string())
					.or_insert_with(|| json!(true));

				Object
					.entry("disableModelInvocation".to_string())
					.or_insert_with(|| json!(false));

				Object
					.entry("enabled".to_string())
					.or_insert_with(|| json!(true));
			},

			"instructions" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));
			},

			"skill" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));

				Object
					.entry("disableModelInvocation".to_string())
					.or_insert_with(|| json!(false));
			},

			"hook" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));
			},

			_ => {},
		}
	}

	Record
}

use serde_json::{Value, json};
