//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase: relative base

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
