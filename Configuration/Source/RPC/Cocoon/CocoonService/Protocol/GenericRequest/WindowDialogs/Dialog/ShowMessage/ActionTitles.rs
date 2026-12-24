//! # WindowDialogs::Dialog::ShowMessage::ActionTitles: action title normaliser

use serde_json::{Value, json};

/// Normalizes action entries to `{ "title": ... }` objects, keeping the
/// offered order, so Sky always has a title to resolve back.
pub(crate) fn Fn(Items:&[Value]) -> Vec<Value> {
	Items
		.iter()
		.map(|Item| {
			match Item {
				Value::String(Title) => json!({ "title": Title }),

				_ => Item.clone(),
			}
		})
		.collect()
}
