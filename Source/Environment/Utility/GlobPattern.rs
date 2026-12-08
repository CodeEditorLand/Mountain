//! Glob pattern extraction helpers for
//! `Workspace::Provider::Trait::FindFilesInWorkspace` calls.
//!
//! VS Code passes glob patterns in several shapes depending on the caller:
//! - Bare string: `"**/*.rs"`
//! - `RelativePattern` object: `{ base, pattern }` or `{ baseUri, pattern }`
//! - Legacy serialised form: `{ value: "**/*.rs" }`
//!
//! These helpers normalise all shapes to a `String` and extract the optional
//! `base` directory for bounded walks.

use serde_json::Value;

/// Extract a glob string from any shape the caller can supply:
/// - Bare string → returned as-is.
/// - Object with `pattern` field (VS Code `RelativePattern`).
/// - Object with `value` field (legacy serialised form).
/// - Object with `Pattern` field (PascalCase variant).
pub(crate) fn ExtractGlobPattern(Pattern:&Value) -> Option<String> {
	match Pattern.as_str() {
		Some(S) => {
			return Some(S.to_string());
		},

		None => {},
	}

	match Pattern.as_object() {
		Some(Obj) => {
			match Obj.get("pattern").and_then(Value::as_str) {
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}

			match Obj.get("value").and_then(Value::as_str) {
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}

			match Obj.get("Pattern").and_then(Value::as_str) {
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}
		},

		None => {},
	}

	None
}

/// Extract a `base` directory from a `RelativePattern`-shaped value.
/// VS Code's `RelativePattern` carries `{ base, pattern }` or
/// `{ baseUri, pattern }`. When present, the file walk is restricted to
/// `base`. Returns `None` for plain glob strings.
pub(crate) fn ExtractRelativeBase(Pattern:&Value) -> Option<String> {
	let Obj = Pattern.as_object()?;

	match Obj.get("base").and_then(Value::as_str) {
		Some(B) => {
			return Some(B.to_string());
		},

		None => {},
	}

	match Obj.get("baseUri") {
		Some(B) => {
			match B.as_str() {
				Some(S) => {
					match S.strip_prefix("file://") {
						Some(Stripped) => {
							return Some(Stripped.to_string());
						},

						None => {},
					}

					return Some(S.to_string());
				},

				None => {},
			}

			match B
				.as_object()
				.and_then(|O| O.get("path"))
				.and_then(Value::as_str)
			{
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}

			match B
				.as_object()
				.and_then(|O| O.get("fsPath"))
				.and_then(Value::as_str)
			{
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}
		},

		None => {},
	}

	None
}
