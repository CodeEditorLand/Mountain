//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::URI::SchemesOf: opener scheme list

/// Normalizes a stored `schemes` field (`"http"` or `["http", "https"]`) into
/// lowercase, deduplicated, non-empty scheme names.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	Value_: &Value,
) -> Vec<String> {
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

		_ => {},
	}

	Schemes
}

use serde_json::Value;
