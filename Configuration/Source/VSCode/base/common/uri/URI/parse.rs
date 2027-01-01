//! # LibraryMountain::VSCode::base::common::uri::URI::parse: parse a URL string
//! into a URI payload
//!
//! ## Contract
//!
//! - `Fn(URL:&str) -> Value`: splits `URL` following VS Code's `URI.parse`
//!   regexp (`uri.ts:84`, `uri.ts:271-284`):
//!   `^(([^:/?#]+?):)?(\/\/([^/?#]*))?([^?#]*)(\?([^#]*))?(#(.*))?`. The scheme
//!   is the text before the first `:` only when no `/`, `?` or `#` precedes it;
//!   an authority exists only after `//`; the path stops at the first `?` or
//!   `#`; the query runs from `?` to the next `#`; the fragment is the rest
//!   after `#`.
//! - `authority`, `path`, `query` and `fragment` are percent-decoded with
//!   `percentDecode::Fn`; the scheme is kept verbatim.
//! - A missing scheme falls back to `file` (VS Code's non-strict `_schemeFix`).
//!   For `http`, `https` and `file` an empty path becomes `/` and a non-empty
//!   path without a leading `/` gains one (VS Code's `_referenceResolution`);
//!   other schemes keep their path verbatim (`foo:api/files/test` -> authority
//!   `""`, path `api/files/test`).
//! - `MUST` return a tagged object for every input (mechanism: every path ends
//!   in `toJSON::Fn`).
//! - `Decode::Fn(Path) -> String`: decodes percent escapes in a URI path.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/parse`.
//!
//! ## Limits
//!
//! - Does not throw on inputs VS Code's `_validateUri` rejects: an illegal
//!   scheme or a path beginning with `//` while the authority is empty (for
//!   example `file:////shares/files/p.cs`) still yields a payload.
//! - A fragment stops at a line terminator (`\n`, `\r`, U+2028, U+2029), as JS
//!   `.` does; any trailing text is ignored.

/// Splits `URL` into a tagged URI payload.
pub fn Fn(URL: &str) -> Value {
	let mut Rest = URL;

	// Optional scheme: `(([^:/?#]+?):)?`. The scheme must be followed by the
	// first `:` before any `/`, `?` or `#`.
	let mut Scheme = "";

	if let Some(Index) =
		Rest.bytes().position(|Byte| matches!(Byte, b':' | b'/' | b'?' | b'#'))
	{
		if Rest.as_bytes()[Index] == b':' && Index > 0 {
			Scheme = &Rest[..Index];

			Rest = &Rest[Index + 1..];
		}
	}

	// Optional authority: `(\/\/([^/?#]*))?`.
	let mut Authority = "";

	if let Some(After_Slashes) = Rest.strip_prefix("//") {
		let End = After_Slashes
			.bytes()
			.position(|Byte| matches!(Byte, b'/' | b'?' | b'#'))
			.unwrap_or(After_Slashes.len());

		Authority = &After_Slashes[..End];

		Rest = &After_Slashes[End..];
	}

	// Path: `([^?#]*)`.
	let Path_End = Rest
		.bytes()
		.position(|Byte| matches!(Byte, b'?' | b'#'))
		.unwrap_or(Rest.len());

	let Raw_Path = &Rest[..Path_End];

	Rest = &Rest[Path_End..];

	// Optional query: `(\?([^#]*))?`.
	let mut Query = "";

	if let Some(After_Question) = Rest.strip_prefix('?') {
		let End = After_Question.find('#').unwrap_or(After_Question.len());

		Query = &After_Question[..End];

		Rest = &After_Question[End..];
	}

	// Optional fragment: `(#(.*))?`.
	let mut Fragment = "";

	if let Some(After_Hash) = Rest.strip_prefix('#') {
		Fragment = After_Hash;

		if let Some(End) = After_Hash.find(|Ch: char| {
			matches!(Ch, '\n' | '\r' | '\u{2028}' | '\u{2029}')
		}) {
			Fragment = &After_Hash[..End];
		}
	}

	let Scheme = if Scheme.is_empty() { "file" } else { Scheme };

	let mut Path = Decode::Fn(Raw_Path);

	// `_referenceResolution` for the hierarchical schemes.
	if matches!(Scheme, "http" | "https" | "file") {
		if Path.is_empty() {
			Path = "/".to_string();
		} else if !Path.starts_with('/') {
			Path.insert(0, '/');
		}
	}

	toJSON::Fn(json!({
		"authority": Decode::Fn(Authority),
		"fragment": Decode::Fn(Fragment),
		"path": Path,
		"query": Decode::Fn(Query),
		"scheme": Scheme,
	}))
}

/// Percent-decoding helper for URI paths.
#[path = "parse/Decode.rs"]
pub mod Decode;

/// Surface id constant.
#[path = "parse/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "parse/Test.rs"]
mod Test;

use serde_json::{Value, json};

use crate::VSCode::base::common::uri::URI::toJSON;
