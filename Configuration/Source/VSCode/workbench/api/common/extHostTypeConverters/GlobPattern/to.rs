//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to: glob pattern extraction
//!
//! ## Contract
//!
//! - `ExtractGlobPattern(<Pattern>) -> Option<String>`: returns the glob string
//!   from a bare string, a `{pattern}` object, a `{value}` object or a
//!   `{Pattern}` object, in that order.
//! - `ExtractRelativeBase(<Pattern>) -> Option<String>`: returns `base`, or
//!   `baseUri` (a `file://` URI string decoded to a native path, or its
//!   `path` converted from URI form / `fsPath` verbatim), for a
//!   `RelativePattern`-shaped object.
//! - Refuses unrecognised shapes with `None` (mechanism: `Option` chain).
//! - `SURFACE`:
//!   `VSCode/workbench/api/common/extHostTypeConverters/GlobPattern/to`
//!   (upstream counterpart: `vs/workbench/api/common/extHostTypeConverters.ts`
//!   `GlobPattern.to` and `RelativePattern`; wire shape `IRelativePatternDto`,
//!   type `IRelativePattern` in `vs/base/common/glob.ts`).
//!
//! ## Limits
//!
//! - Does not validate or compile the glob.
//! - `base` is returned verbatim; only `baseUri` is converted from URI form.
//! - Returns `None` for plain glob strings from `ExtractRelativeBase`.

use serde_json::Value;

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str =
	"VSCode/workbench/api/common/extHostTypeConverters/GlobPattern/to";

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
					|> Map(URIToPath)
					|> Default));
			}

			match M!(B |> Key("path") |> Texted) {
				Some(P) => {
					return Some(URIPathToNative(P));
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

/// Converts a `file://` URI string (or a bare path) to a native path string.
fn URIToPath(Text:&str) -> String {
	if Text.starts_with("file://") {
		return crate::VSCode::base::common::uri::URI::file::ToPath(Text)
			.to_string_lossy()
			.into_owned();
	}

	Text.to_string()
}

/// Converts a VS Code `baseUri.path` value to a native path string. On
/// Windows the URI drive form is `/C:/...`; the leading slash and forward
/// separators are URI syntax, not a filesystem path.
fn URIPathToNative(Text:&str) -> String {
	#[cfg(windows)]
	{
		if Text.len() >= 3
			&& Text.starts_with('/')
			&& Text.as_bytes()[1].is_ascii_alphabetic()
			&& Text.as_bytes()[2] == b':'
		{
			return Text[1..].replace('/', "\\");
		}
	}

	Text.to_string()
}
