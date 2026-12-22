//! # Mountain::IPC::URIComponents::FromFilePath: `file://` URI from a path
//!
//! ## Contract
//!
//! - `Fn(Path:S) -> Value` (where `S: AsRef<str>`): builds the `URIComponents`
//!   object `{scheme: "file", authority: "", path: <Path>, query: "", fragment:
//!   ""}` and stamps `$mid: 1` through `StampMidURI`.
//! - `MUST` pass `Path` through verbatim: no percent-encoding and no
//!   normalisation (mechanism: the value is assigned to `path` as given).
//! - `URL(Path: &Path) -> String`: renders a filesystem path as a canonical
//!   `file://` URL string through `url::Url::from_file_path`, so a Windows
//!   drive path becomes `file:///C:/...` rather than the unparseable
//!   `file://C:\...` a literal prefix produces.
//! - `ToPath(Text: &str) -> PathBuf`: converts a `file://` URI string to a
//!   native path through `url::Url::to_file_path` (percent escapes and the
//!   Windows `/C:/...` drive form decoded); a value without a `file://` scheme
//!   passes through verbatim.
//! - `FromRequest(Params: &Value) -> PathBuf`: reads a bare string or a
//!   `{ "uri": ... }` object parameter and converts it with `ToPath`.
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

/// Builds a canonical `file://` URL string for a filesystem path.
///
/// `Url::from_file_path` turns a Windows drive path into `file:///C:/...`;
/// the literal `file://` + path spelling has no `/` after the authority on
/// Windows, so `FromURL` would read its path as empty. A path that cannot be
/// represented as an absolute file URL keeps the literal prefix.
pub fn URL(Path:&std::path::Path) -> String {
	match url::Url::from_file_path(Path) {
		Ok(Url) => Url.to_string(),

		Err(()) => format!("file://{}", Path.to_string_lossy()),
	}
}

/// Converts a `file://` URI string (or a bare path) to a native path.
///
/// `url::Url::to_file_path` decodes percent escapes and turns the URI drive
/// form `/C:/...` into `C:\...` on Windows. Text without a `file://` scheme is
/// already a path and is returned verbatim; a `file://` string that does not
/// parse loses only its literal prefix.
pub fn ToPath(Text:&str) -> std::path::PathBuf {
	if Text.starts_with("file://") {
		if let Ok(Url) = url::Url::parse(Text) {
			if let Ok(Path) = Url.to_file_path() {
				return Path;
			}
		}

		return std::path::PathBuf::from(Text.trim_start_matches("file://"));
	}

	std::path::PathBuf::from(Text)
}

/// Reads a bare string or `{ "uri": ... }` parameter as a native path.
///
/// This is the filesystem-path counterpart of the generated `Uri_Value`
/// shape: a `file://` URI is decoded through `Url::to_file_path` instead of
/// having its literal prefix removed, which left `/C:/...` on Windows.
pub fn FromRequest(Params:&serde_json::Value) -> std::path::PathBuf {
	let Raw = Params
		.as_str()
		.or_else(|| Params.get("uri").and_then(serde_json::Value::as_str))
		.unwrap_or("");

	ToPath(Raw)
}
