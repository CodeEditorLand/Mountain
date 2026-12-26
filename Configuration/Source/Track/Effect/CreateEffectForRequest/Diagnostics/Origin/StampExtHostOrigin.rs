//! # CreateEffectForRequest::Diagnostics::Origin::StampExtHostOrigin: ext-host origin stamper
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: stamps `origin: "extHost0"` on every marker in
//!   `Entries` that has no origin.
//!
//! ## Limits
//!
//! - Leaves an existing `origin` untouched and ignores non-object markers and
//!   non-array `Entries`.

/// Stamps `origin: "extHost0"` on every marker in `Entries` that has no origin.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) fn Fn(
	Entries:&Value,
) -> Value {

	let mut Stamped = Entries.clone();

	let Some(Items) = Stamped.as_array_mut() else {
		return Stamped;
	};

	for Entry in Items.iter_mut() {
		let Markers = match Entry {
			Value::Array(Parts) => Parts.get_mut(1),

			Value::Object(Map) => {
				if Map.contains_key("markers") {
					Map.get_mut("markers")
				} else {
					Map.get_mut("diagnostics")
				}
			},

			_ => None,
		};

		let Some(Value::Array(Markers)) = Markers else {
			continue;
		};

		for Marker in Markers.iter_mut() {
			if let Value::Object(Map) = Marker {
				Map.entry("origin".to_string())
					.or_insert_with(|| json!(super::ExtHostOrigin::Const));
			}
		}
	}

	Stamped
}

use serde_json::{Value, json};
