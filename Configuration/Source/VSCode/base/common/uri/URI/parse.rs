//! # LibraryMountain::VSCode::base::common::uri::URI::parse: parse a URL string
//! into a URI payload
//!
//! ## Contract
//!
//! - `Fn(URL:&str) -> Value`: splits `URL` into `{scheme, authority, path,
//!   query: "", fragment: ""}` and stamps `$mid: 1`; a `file://` prefix takes
//!   the rest as authority plus path, any other `scheme:path` splits at the
//!   first `:` and strips leading `//` from the path part. Percent escapes in
//!   `path` are decoded, matching VS Code's URI `path` (which stores the
//!   decoded path).
//! - `MUST` return a tagged object for every input (mechanism: every arm ends
//!   in `toJSON::Fn`).
//! - `SURFACE`: `VSCode/base/common/uri/URI/parse`.
//!
//! ## Limits
//!
//! - Always returns an empty `query` and `fragment`; a query or fragment in
//!   `URL` stays in `path` (and is decoded with it).
//! - `file://host` with no following `/` yields `path: ""` instead of `"host"`.
//! - A string without `:` becomes `{scheme: "file", path: <URL>}`; it is not
//!   rejected.

use serde_json::{Value, json};

use crate::VSCode::base::common::uri::URI::toJSON;

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/parse";

/// Splits `URL` into a tagged URI payload.
pub fn Fn(URL:&str) -> Value {
	match URL.strip_prefix("file://") {
		Some(Rest) => {
			let (Authority, Path) = match Rest.find('/') {
				Some(0) => ("", Rest),

				Some(Index) => (&Rest[..Index], &Rest[Index..]),

				None => ("", ""),
			};

			return toJSON::Fn(json!({
				"authority": Authority,
				"fragment": "",
				"path": Decode(Path),
				"query": "",
				"scheme": "file",
			}));
		},

		None => {},
	}

	match URL.split_once(':') {
		Some((Scheme, PathPart)) => {
			let Trimmed = PathPart.trim_start_matches("//");

			let (Authority, Path) = match Trimmed.find('/') {
				Some(0) => ("", Trimmed),

				Some(Index) => (&Trimmed[..Index], &Trimmed[Index..]),

				None => ("", Trimmed),
			};

			return toJSON::Fn(json!({
				"authority": Authority,
				"fragment": "",
				"path": Decode(Path),
				"query": "",
				"scheme": Scheme,
			}));
		},

		_ => {},
	}

	toJSON::Fn(json!({
		"authority": "",
		"fragment": "",
		"path": Decode(URL),
		"query": "",
		"scheme": "file",
	}))
}

/// Decodes percent escapes in a URI path. VS Code's URI `path` is
/// the decoded path; leaving `%20` in it makes a later `URI.revive`/`fsPath`
/// address a file whose name literally contains `%20`.
fn Decode(Path:&str) -> String {
	crate::VSCode::base::common::uri::URI::percentDecode::Fn(Path)
}
