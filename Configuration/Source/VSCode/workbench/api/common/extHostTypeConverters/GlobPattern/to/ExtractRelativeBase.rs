//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase: relative base
//!
//! ## Contract
//!
//! - `Fn(<Pattern>) -> Option<String>`: extracts the base directory from a
//!   `RelativePattern`-shaped value: legacy `base` verbatim, or `baseUri` as a
//!   `file://` string (`URIToPath`), a VS Code URI-components object with
//!   `scheme`/`authority` (`URI::fsPath::Fn`, so UNC authorities and drive
//!   letters follow `fsPath` rules), a bare `{path}` (converted with
//!   `URIPathToNative`) or `{fsPath}` verbatim. Plain glob strings and other
//!   shapes return `None`.
//! - `Surface::Const`:
//!   `VSCode/workbench/api/common/extHostTypeConverters/GlobPattern/to`.
//!
//! ## Limits
//!
//! - Does not validate or resolve the base path; `filenamePatterns`-style globs
//!   are not compiled.

/// Extract a `base` directory from a `RelativePattern`-shaped value.
/// VS Code's `RelativePattern` carries `{ base, pattern }` or
/// `{ baseUri, pattern }`. When present, the file walk is restricted to
/// `base`. Returns `None` for plain glob strings.
pub(crate) fn Fn(Pattern:&Value) -> Option<String> {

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
					|> Map(URIToPath::Fn)
					|> Default));
			}

			if B.is_object()

				&& (B.get("scheme").is_some() || B.get("authority").is_some())

			{
				return Some(
					crate::VSCode::base::common::uri::URI::fsPath::Fn(B),
				);
			}

			match M!(B |> Key("path") |> Texted) {
				Some(P) => {
					return Some(URIPathToNative::Fn(P));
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

use serde_json::Value;

use super::{URIPathToNative, URIToPath};
