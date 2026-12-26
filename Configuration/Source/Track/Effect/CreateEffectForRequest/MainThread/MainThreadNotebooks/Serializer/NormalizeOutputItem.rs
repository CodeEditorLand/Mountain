//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::NormalizeOutputItem: output item normalizer

/// Normalizes one notebook output item to `{ mime, valueBytes: "<base64>" }`.
pub(in super::super) fn Fn(Item:&Value) -> Value {

	let mut Out = Item.clone();

	let Source = Item
		.get("valueBytes")
		.or_else(|| Item.get("ValueBytes"))
		.or_else(|| Item.get("value"))
		.or_else(|| Item.get("Value"));

	if let Some(Source) = Source {
		if let Some(Encoded) = super::Base64Of::Fn(Source) {
			if let Some(Object) = Out.as_object_mut() {
				Object.insert("valueBytes".to_string(), json!(Encoded));

				Object.remove("value");

				Object.remove("Value");

				Object.remove("ValueBytes");
			}
		}
	}

	Out
}

use serde_json::{Value, json};
