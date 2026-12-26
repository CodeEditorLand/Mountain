//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::ShowTextDocument::ShowTextDocumentPayload: show-text-document payload normalizer
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: normalizes `Window.ShowTextDocument` parameters
//!   (positional `[uri, options]` or object `{uri, viewColumn, preserveFocus,
//!   selection, pinned, position, options}`) into the
//!   `sky://window/showTextDocument` payload.

/// Normalizes `Window.ShowTextDocument` parameters (positional
/// `[uri, options]` or object `{uri, viewColumn, preserveFocus, selection,
/// pinned, position, options}`) into the `sky://window/showTextDocument`
/// payload.
pub fn Fn(Parameters:&Value) -> Value {

	let Positional = Parameters.is_array();

	let URI = match Positional {
		true => Parameters.get(0).cloned().unwrap_or(Value::Null),

		false => Parameters.get("uri").cloned().unwrap_or(Value::Null),
	};

	let Options = match Positional {
		true => Parameters.get(1).cloned().unwrap_or(Value::Null),

		false => Parameters.clone(),
	};

	let Nested = Options
		.get("options")
		.filter(|Each| Each.is_object())
		.cloned()
		.unwrap_or(Value::Null);

	let ViewColumn = super::ShowViewColumnOf::Fn(&Options, &Nested);

	let PreserveFocus = Options
		.get("preserveFocus")
		.and_then(Value::as_bool)
		.or_else(|| Nested.get("preserveFocus").and_then(Value::as_bool))
		.unwrap_or(false);

	let Selection = Options
		.get("selection")
		.cloned()
		.or_else(|| Nested.get("selection").cloned())
		.filter(|Each| !Each.is_null());

	let Pinned = Options
		.get("pinned")
		.and_then(Value::as_bool)
		.or_else(|| Nested.get("pinned").and_then(Value::as_bool));

	let mut Payload = json!({
		"preserveFocus": PreserveFocus,
		"uri": URI,
		"viewColumn": ViewColumn,
	});

	if let Some(Selection) = Selection {
		Payload["selection"] = Selection;
	}

	if let Some(Pinned) = Pinned {
		Payload["pinned"] = serde_json::Value::Bool(Pinned);
	}

	Payload
}

use serde_json::{Value, json};
