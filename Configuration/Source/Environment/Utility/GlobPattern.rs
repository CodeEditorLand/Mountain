//! # Mountain::Environment::Utility::GlobPattern
//!
//! ## What this is
//!
//! Glob-pattern extraction helpers for
//! `Workspace::Provider::Trait::FindFilesInWorkSpace`: `ExtractGlobPattern`
//! accepts a bare string, `{pattern}`/`{value}`/`{Pattern}` objects and returns
//! the glob string; `ExtractRelativeBase` pulls `base` or `baseUri`
//! (`file://` stripped, or `path`/`fsPath`) from a `RelativePattern`.
//!
//! ## What it refuses
//!
//! - Unrecognised shapes: `None`.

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
