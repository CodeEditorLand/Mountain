//! # CreateEffectForRequest::Diagnostics::URI::ChangedURIKeysOf: changed URI key reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Vec<String>`: returns the URI keys changed by an entries
//!   payload, deduplicated in order; accepts the vanilla `[uri, markers,
//!   isTruncated]` shape, Mountain's `[uri, markers]` shape and `{ uri, markers
//!   }` objects; entries whose URI cannot be parsed are skipped (the provider
//!   skips them too).
//!
//! ## Limits
//!
//! - Skips an entry whose markers are neither null nor an array, matching the
//!   provider.

/// Returns the URI keys changed by an entries payload, deduplicated in order.
///
/// Accepts the vanilla `[uri, markers, isTruncated]` shape, Mountain's
/// `[uri, markers]` shape and `{ uri, markers }` objects; entries whose URI
/// cannot be parsed are skipped (the provider skips them too).
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) fn Fn(
	Entries:&Value,
) -> Vec<String> {

	let mut Keys = Vec::new();

	let mut Seen = BBTreeSet::new();

	let Some(Items) = Entries.as_array() else {
		return Keys;
	};

	for Entry in Items {
		let (URIValue, MarkersValue) = match Entry {
			Value::Array(Parts) => (Parts.first(), Parts.get(1)),

			Value::Object(Map) => {
				(
					Map.get("uri")
						.or_else(|| Map.get("resource"))
						.or_else(|| Map.get("uriComponents")),

					Map.get("markers").or_else(|| Map.get("diagnostics")),
				)
			},

			_ => (None, None),
		};

		let Some(URIValue) = URIValue else {
			continue;
		};

		// The provider skips an entry whose markers are neither null nor an
		// array; keep the changed-URI list aligned with that rule.
		if let Some(MarkersValue) = MarkersValue {
			if !MarkersValue.is_null() && !MarkersValue.is_array() {
				continue;
			}
		}

		let Ok(URI) = crate::VSCode::base::common::uri::URI::from::Fn(URIValue)

		else {
			continue;
		};

		let Key = URI.to_string();

		if Key.is_empty() || !Seen.insert(Key.clone()) {
			continue;
		}

		Keys.push(Key);
	}

	Keys
}

use serde_json::Value;

use bbtree::unsync::BBTreeSet;
