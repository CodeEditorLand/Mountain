//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::URI::URIStringOf: target URI text

/// Converts a `targetUri` result (string or URI components object) into a URI
/// string.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	Value_:&Value,
) -> Option<String> {
	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			for Key in ["href", "external", "value"] {
				if let Some(Text) = M!(Object |> Key(Key) |> Texted) {
					if !Text.is_empty() {
						return Some(Text.to_string());
					}
				}
			}

			let Authority = M!(Texted(Object, "authority", ""));

			let Path = M!(Texted(Object, "path", ""));

			let Query = M!(Texted(Object, "query", ""));

			let Fragment = M!(Texted(Object, "fragment", ""));

			let mut Text =
				format!("{}:", M!(Object |> Key("scheme") |> Texted)?);

			if !Authority.is_empty() {
				Text.push_str("//");

				Text.push_str(Authority);
			}

			if !Path.is_empty() {
				if !Authority.is_empty() && !Path.starts_with('/') {
					Text.push('/');
				}

				Text.push_str(Path);
			}

			if !Query.is_empty() {
				Text.push('?');

				Text.push_str(Query);
			}

			if !Fragment.is_empty() {
				Text.push('#');

				Text.push_str(Fragment);
			}

			Some(Text)
		},

		_ => None,
	}
}

use serde_json::Value;
