//! Glob pattern extraction helpers for
//! `Workspace::Provider::Trait::FindFilesInWorkSpace` calls.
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

	if let Some(B) = M!(Obj |> Key("base") |> Texted) {
		return Some(B.to_string());
	}

	if let Some(B) = M!(Obj |> Key("baseUri")) {
		if M!(B |> Str).is_some() {
			return Some(M!(B
				|> Str
				|> Map(|S| S.strip_prefix("file://").unwrap_or(S).to_string())
				|> Default));
		}

		if let Some(P) = M!(B |> Key("path") |> Texted) {
			return Some(P.to_string());
		}

		if let Some(P) = M!(B |> Key("fsPath") |> Texted) {
			return Some(P.to_string());
		}
	}

	None
}
