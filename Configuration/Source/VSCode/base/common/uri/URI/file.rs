//! # LibraryMountain::VSCode::base::common::uri::URI::file: `file://` URI from a
//! path
//!
//! ## Contract
//!
//! - `Fn(Path:S) -> Value` (where `S: AsRef<str>`): builds the URI payload
//!   object `{scheme: "file", authority, path, query: "", fragment: ""}` and
//!   stamps `$mid: 1` through `toJSON`.
//! - `MUST` put `path` in URI form without percent-encoding: a Windows drive
//!   path becomes `/C:/...` with forward slashes, and a UNC path carries its
//!   host in `authority` (VS Code's URI `path` is decoded; its `uriToFsPath`
//!   only recognises the `/C:/...` drive form).
//! - `URL(Path: &Path) -> String`: renders a filesystem path as a canonical
//!   `file://` URL string through `url::Url::from_file_path`, so a Windows
//!   drive path becomes `file:///C:/...` rather than the unparseable
//!   `file://C:\...` a literal prefix produces.
//! - `ToPath(Text: &str) -> PathBuf`: converts a `file://` URI string to a
//!   native path through `url::Url::to_file_path` (percent escapes and the
//!   Windows `/C:/...` drive form decoded), and on Windows converts a bare URI
//!   path (`/C:/...`, `//server/share`) to its native form; other values pass
//!   through verbatim.
//! - `FromRequest(Params: &Value) -> PathBuf`: reads a bare string or a `{
//!   "uri": ... }` object parameter and converts it with `ToPath`.
//! - `SURFACE`: `VSCode/base/common/uri/URI/file`.
//!
//! ## Limits
//!
//! - Does not check that `Path` is absolute or exists; a relative path keeps
//!   its relative spelling.
//! - Does not encode spaces, `#`, `?` or non-ASCII characters; the renderer
//!   receives the decoded string.

use serde_json::{Value, json};

use crate::VSCode::base::common::uri::URI::toJSON;

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/file";

/// Builds a tagged `file` URI component for `Path` in URI form.
pub fn Fn<S:AsRef<str>>(Path:S) -> Value {
	let Text:&str = Path.as_ref();

	let (Authority, UriPath) = Components(Text);

	toJSON::Fn(json!({
		"authority": Authority,
		"fragment": "",
		"path": UriPath,
		"query": "",
		"scheme": "file",
	}))
}

/// Splits a filesystem path (or `file://` URL) into `(authority, path)` in
/// decoded URI form.
fn Components(Text:&str) -> (String, String) {
	if Text.starts_with("file://") {
		if let Ok(Url) = url::Url::parse(Text) {
			return (
				Url.host_str().unwrap_or("").to_string(),
				crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					Url.path(),
				),
			);
		}
	}

	if let Ok(Url) = url::Url::from_file_path(std::path::Path::new(Text)) {
		return (
			Url.host_str().unwrap_or("").to_string(),
			crate::VSCode::base::common::uri::URI::percentDecode::Fn(
				Url.path(),
			),
		);
	}

	#[cfg(windows)]
	{
		let Raw = Text.replace('\\', "/");

		let Slashed = match Raw.strip_prefix("//?/") {
			Some(Rest) => {
				if let Some(Unc) = Rest
					.strip_prefix("UNC/")
					.or_else(|| Rest.strip_prefix("unc/"))
				{
					format!("//{Unc}")
				} else {
					Rest.to_string()
				}
			},

			None => Raw.clone(),
		};

		if let Some(Rest) = Slashed.strip_prefix("//") {
			return match Rest.split_once('/') {
				Some((Host, Tail)) => (Host.to_string(), format!("/{Tail}")),

				None => (Rest.to_string(), String::new()),
			};
		}

		let Bytes = Slashed.as_bytes();

		if Bytes.len() >= 2
			&& Bytes[0].is_ascii_alphabetic()
			&& Bytes[1] == b':'
		{
			return (String::new(), format!("/{Slashed}"));
		}

		return (String::new(), Slashed);
	}

	#[cfg(not(windows))]
	{
		(String::new(), Text.to_string())
	}
}

/// Builds a canonical `file://` URL string for a filesystem path.
///
/// `Url::from_file_path` turns a Windows drive path into `file:///C:/...`;
/// the literal `file://` + path spelling has no `/` after the authority on
/// Windows, so `parse::Fn` would read its path as empty. A path that cannot be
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

	// A VS Code URI `path` is `/C:/...` for a Windows drive and
	// `//server/share` for a UNC path; neither is a valid native path.
	#[cfg(windows)]
	{
		let Bytes = Text.as_bytes();

		if Bytes.len() >= 3
			&& Bytes[0] == b'/'
			&& Bytes[1].is_ascii_alphabetic()
			&& Bytes[2] == b':'
		{
			return std::path::PathBuf::from(Text[1..].replace('/', "\\"));
		}

		if Text.starts_with("//") {
			return std::path::PathBuf::from(Text.replace('/', "\\"));
		}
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
