//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::ToolDTOOf: ext-host tool DTO builder

/// Builds one ext-host `$getTools` / `$onDidChangeTools` DTO from a stored
/// tool registration (`extHostLanguageModelTools.js` reads `id`,
/// `displayName`, `modelDescription`, `inputSchema`, `tags`,
/// `fullReferenceName`, `userDescription`, `toolReferenceName`,
/// `legacyToolReferenceFullNames` and `source`).
pub(in super::super::super) fn Fn(Entry:&Value) -> Option<Value> {

	let ID = Entry
		.get("id")
		.or_else(|| Entry.get("name"))
		.or_else(|| Entry.get("displayName"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if ID.is_empty() {
		return None;
	}

	let DisplayName =
		Entry.get("displayName").and_then(Value::as_str).unwrap_or(ID);

	let ModelDescription = Entry
		.get("modelDescription")
		.or_else(|| Entry.get("description"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let InputSchema = Entry
		.get("inputSchema")
		.cloned()
		.filter(|Value_| !Value_.is_null())
		.unwrap_or_else(|| json!({}));

	let Tags = Entry
		.get("tags")
		.cloned()
		.filter(|Value_| Value_.is_array())
		.unwrap_or_else(|| json!([]));

	let mut Source = Entry
		.get("source")
		.cloned()
		.unwrap_or_else(|| json!({ "label": "", "type": "extension" }));

	if let Some(Object) = Source.as_object_mut() {
		if Object.get("type").and_then(Value::as_str) == Some("extension")

			&& !Object.contains_key("extensionId")

		{
			Object.insert("extensionId".to_string(), json!({ "value": "" }));
		}
	}

	Some(json!({
		"displayName": DisplayName,
		"fullReferenceName": Entry.get("fullReferenceName").cloned().unwrap_or(Value::Null),
		"id": ID,
		"inputSchema": InputSchema,
		"legacyToolReferenceFullNames": Entry
			.get("legacyToolReferenceFullNames")
			.cloned()
			.unwrap_or_else(|| json!([])),
		"modelDescription": ModelDescription,
		"source": Source,
		"tags": Tags,
		"toolReferenceName": Entry
			.get("toolReferenceName")
			.cloned()
			.unwrap_or(Value::Null),
		"userDescription": Entry
			.get("userDescription")
			.cloned()
			.unwrap_or(Value::Null),
	}))
}

use serde_json::{Value, json};
