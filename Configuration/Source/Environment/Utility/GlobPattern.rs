//! # Mountain::Environment::Utility::GlobPattern: glob pattern extraction
//!
//! ## Contract
//!
//! - `ExtractGlobPattern(<Pattern>) -> Option<String>`: returns the glob string
//!   from a bare string, a `{pattern}` object, a `{value}` object or a
//!   `{Pattern}` object, in that order.
//! - `ExtractRelativeBase(<Pattern>) -> Option<String>`: returns `base`, or
//!   `baseUri` (string with `file://` stripped, or its `path`/`fsPath`), for a
//!   `RelativePattern`-shaped object.
//! - Refuses unrecognised shapes with `None` (mechanism: `Option` chain).
//!
//! ## Limits
//!
//! - Does not validate or compile the glob.
//! - Does not percent-decode `baseUri`; only strips a literal `file://` prefix.
//! - Returns `None` for plain glob strings from `ExtractRelativeBase`.

use serde_json::Value;

/// Extract a glob string from any shape the caller can supply:
/// - Bare string → returned as-is.
/// - Object with `pattern` field (VS Code `RelativePattern`).
/// - Object with `value` field (legacy serialised form).
/// - Object with `Pattern` field (PascalCase variant).
pub(crate) fn ExtractGlobPattern(Pattern:&Value) -> Option<String> {

	M!(Pattern
		|> Str
		|> Map(str::to_string)
		|> Or_Else(|| M!(Pattern
			|> Key("pattern")
			|> Texted
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Pattern
			|> Key("value")
			|> Texted
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Pattern
			|> Key("Pattern")
			|> Texted
			|> Map(str::to_string))))
}

/// Extract a `base` directory from a `RelativePattern`-shaped value.
/// VS Code's `RelativePattern` carries `{ base, pattern }` or
/// `{ baseUri, pattern }`. When present, the file walk is restricted to
/// `base`. Returns `None` for plain glob strings.
pub(crate) fn ExtractRelativeBase(Pattern:&Value) -> Option<String> {

	let Obj = Pattern.as_object()?;

	match M!(Obj |> Key("base") |> Texted) {
		Some(B) => {
			return Some(B.to_string());
		},

		None => {},
	}

	match M!(Obj |> Key("baseUri")) {
		Some(B) => {
			if M!(B |> Str).is_some() {
				return Some(M!(B
					|> Str
					|> Map(|S| S.strip_prefix("file://").unwrap_or(S).to_string())
					|> Default));
			}

			match M!(B |> Key("path") |> Texted) {
				Some(P) => {
					return Some(P.to_string());
				},

				None => {},
			}

			match M!(B |> Key("fsPath") |> Texted) {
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
