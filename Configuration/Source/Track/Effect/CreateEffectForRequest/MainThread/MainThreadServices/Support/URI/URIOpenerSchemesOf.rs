//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::URI::URIOpenerSchemesOf: opener scheme normalizer

/// Normalizes an external-URI-opener schemes parameter (`"http"` or
/// `["http", "https"]`) into lowercase, deduplicated, non-empty scheme names.
pub(crate) fn Fn(Value_: &Value) -> Vec<String> {
	let mut Schemes: Vec<String> = Vec::new();

	let mut Push = |Raw: &str| {
		let Scheme = Raw.trim().to_lowercase();

		if !Scheme.is_empty() && !Schemes.contains(&Scheme) {
			Schemes.push(Scheme);
		}
	};

	match Value_ {
		Value::String(Text) => Push(Text),

		Value::Array(Items) => {
			for Item in Items {
				if let Some(Text) = Item.as_str() {
					Push(Text);
				}
			}
		},

		Value::Object(Object) => {
			match Object.get("schemes") {
				Some(Value::String(Text)) => Push(Text),

				Some(Value::Array(Items)) => {
					for Item in Items {
						if let Some(Text) = Item.as_str() {
							Push(Text);
						}
					}
				},

				_ => {},
			}
		},

		_ => {},
	}

	Schemes
}

use serde_json::Value;
