//! # Mountain::IPC::URIComponents::FromFilePath: `file://` URI from a path
//!
//! ## Contract
//!
//! - `Fn(Path:S) -> Value` (where `S: AsRef<str>`): builds the `URIComponents`
//!   object `{scheme: "file", authority: "", path: <Path>, query: "", fragment:
//!   ""}` and stamps `$mid: 1` through `StampMidURI`.
//! - `MUST` pass `Path` through verbatim: no percent-encoding and no
//!   normalisation (mechanism: the value is assigned to `path` as given).
//!
//! ## Limits
//!
//! - Does not check that `Path` is absolute or exists.
//! - Does not encode spaces, `#`, `?` or non-ASCII characters; the renderer
//!   receives the raw string.

use serde_json::{Value, json};

use crate::IPC::URIComponents::StampMidURI;

/// Builds a tagged `file` URI component whose `path` is `Path` verbatim.
pub fn Fn<S:AsRef<str>>(Path:S) -> Value {

	StampMidURI::Fn(json!({
		"authority": "",
		"fragment": "",
		"path": Path.as_ref(),
		"query": "",
		"scheme": "file",
	}))
}
