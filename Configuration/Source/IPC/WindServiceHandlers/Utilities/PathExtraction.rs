//! # LibraryMountain::IPC::WindServiceHandlers::Utilities::PathExtraction: path decode
//!
//! ## Contract
//!
//! - `Fn(Argument: &Value) -> Result<String, String>`: extracts a path from a
//!   plain string, else a non-empty `fsPath`, else a non-empty `path`, else a
//!   `file://` `external`; `fsPath` is returned as sent, the other forms go
//!   through `NormalizeURIPath`.
//! - `PercentDecode(Input: &str) -> String`: delegates to
//!   `crate::VSCode::base::common::uri::URI::percentDecode::Fn`.
//! - `MUST` remap `/User/` (and `/User`) onto `UserdataDir::Get::Fn` and
//!   `/Static/Application/` (or the slash-less form) onto
//!   `ApplicationRoot::Get::Fn` (mechanism: `ResolveUserdataPath` /
//!   `ResolveStaticApplicationPath`).
//! - `MUST` strip the leading `/` from `/C:/...` and replace `/` with `\` on
//!   Windows (mechanism: `#[cfg(target_os = "windows")]` branch).
//! - Refuses a non-string/non-URI argument with `"File path must be a string or
//!   URI object with path/fsPath field"` (mechanism: `match` + `Err(String)`).
//!
//! ## Limits
//!
//! - An `external` value without the `file://` scheme is not accepted.
//! - `fsPath` is not percent-decoded, remapped or Windows-normalised; it is
//!   returned verbatim when non-empty.
//! - An empty `fsPath` or `path` is skipped and the next shape is tried.

use serde_json::Value;

use super::{
	ApplicationRoot::Get::Fn as get_static_application_root,
	UserdataDir::Get::Fn as get_userdata_base_dir,
};
use crate::dev_log;

/// Extracts a filesystem path from a VS Code argument.
///
/// VS Code sends URI objects `{ scheme: "file", path: "/C:/foo", fsPath:
/// "C:\\foo" }` but Mountain handlers expect platform-native path strings.
/// Windows URI paths have a leading slash: `/C:/Users/...` -> strip it.
/// Unix paths start with `/` normally.
///
/// # Errors
///
/// Returns `"File path must be a string or URI object with path/fsPath field"`
/// when no accepted string, `fsPath`, `path` or `file://` `external` is
/// present.
pub fn Fn(Argument:&Value) -> Result<String, String> {
	match M!(Argument |> Str) {
		Some(Path) => {
			return Ok(NormalizeURIPath(Path));
		},

		None => {},
	}

	match M!(Argument |> Key("fsPath") |> Texted) {
		Some(FSPath) => {
			if !FSPath.is_empty() {
				return Ok(FSPath.to_string());
			}
		},

		None => {},
	}

	match M!(Argument |> Key("path") |> Texted) {
		Some(Path) => {
			if !Path.is_empty() {
				return Ok(NormalizeURIPath(Path));
			}
		},

		None => {},
	}

	match M!(Argument |> Key("external") |> Texted) {
		Some(External) => {
			if External.starts_with("file://") {
				return Ok(NormalizeURIPath(
					External.trim_start_matches("file://"),
				));
			}
		},

		None => {},
	}

	Err("File path must be a string or URI object with path/fsPath field"
		.to_string())
}

/// Percent-decodes, remaps userdata/static prefixes and normalises Windows
/// drive paths.
fn NormalizeURIPath(Path:&str) -> String {
	let Decoded = PercentDecode(Path);

	let Resolved = ResolveUserdataPath(&Decoded);

	let Resolved = ResolveStaticApplicationPath(&Resolved);

	#[cfg(target_os = "windows")]
	{
		let Trimmed = if Resolved.len() >= 3
			&& Resolved.starts_with('/')
			&& Resolved.as_bytes().get(2) == Some(&b':')
		{
			Resolved[1..].to_string()
		} else {
			Resolved
		};

		Trimmed.replace('/', "\\")
	}

	#[cfg(not(target_os = "windows"))]
	{
		Resolved
	}
}

/// Joins a `/User/...` or `/User` path onto the userdata base directory.
fn ResolveUserdataPath(Path:&str) -> String {
	if !Path.starts_with("/User/") && Path != "/User" {
		return Path.to_string();
	}

	let Resolved = format!("{}{}", get_userdata_base_dir(), Path);

	dev_log!("vfs", "resolve_userdata: {} -> {}", Path, Resolved);

	Resolved
}

/// Maps paths starting with `/Static/Application/` (and any other
/// `/Static/...` asset, e.g. `/Static/node_modules/...` from
/// `importAMDNodeModule`, `/Static/Bundled/...`) to the real Sky Target
/// directory. Also accepts the leading-slash-less form: the WASM loader
/// (`vscode-oniguruma` -> `onig.wasm`) resolves asset URLs relative to the
/// current document, which strips the leading slash before the path reaches
/// `file:read`; without this branch `tokio::fs::read` would receive a relative
/// path and fail with ENOENT.
fn ResolveStaticApplicationPath(Path:&str) -> String {
	// Other `/Static/...` assets live under the Sky Target's `Static/`
	// directory beside `Static/Application`.
	if Path.starts_with("/Static/") || Path.starts_with("Static/") {
		if let Some(Root) = get_static_application_root() {
			let Resolved = if Path.starts_with('/') {
				format!("{}{}", Root, Path)
			} else {
				format!("{}/{}", Root, Path)
			};

			dev_log!("vfs", "resolve_static: {} -> {}", Path, Resolved);

			return Resolved;
		}

		return Path.to_string();
	}

	let Normalized = if Path.starts_with("/Static/Application/")
		|| Path == "/Static/Application"
	{
		Path.to_string()
	} else if Path.starts_with("Static/Application/")
		|| Path == "Static/Application"
	{
		format!("/{}", Path)
	} else {
		return Path.to_string();
	};

	match get_static_application_root() {
		Some(Root) => {
			let Resolved = format!(
				"{}/Static/Application{}",
				Root,
				Normalized.strip_prefix("/Static/Application").unwrap_or("")
			);

			dev_log!("vfs", "resolve_static: {} -> {}", Path, Resolved);

			Resolved
		},

		None => Path.to_string(),
	}
}

/// Decodes percent-encoded characters in URI paths. Single owner:
/// `crate::VSCode::base::common::uri::URI::percentDecode::Fn`.
pub fn PercentDecode(Input:&str) -> String {
	crate::VSCode::base::common::uri::URI::percentDecode::Fn(Input)
}

/// Proves path extraction prefers `fsPath` over `path`, percent-decodes
/// `path`, strips `file://` from `external`, and refuses non-string or empty
/// arguments.
#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// A plain string argument is returned unchanged.
	#[test]
	fn test_plain_string_passthrough() {
		assert_eq!(Fn(&json!("/tmp/plain.txt")).unwrap(), "/tmp/plain.txt");
	}

	/// `fsPath` wins over `path` when both are present.
	#[test]
	fn test_fspath_preferred_over_path() {
		assert_eq!(
			Fn(
				&json!({ "fsPath": "/tmp/from-fspath.txt", "path": "/tmp/from-path.txt" })
			)
			.unwrap(),
			"/tmp/from-fspath.txt"
		);
	}

	/// A percent-encoded `path` is decoded as UTF-8.
	#[test]
	fn test_path_percent_decoding() {
		assert_eq!(
			Fn(&json!({ "path": "/tmp/caf%C3%A9%20menu.txt" })).unwrap(),
			"/tmp/café menu.txt"
		);
	}

	/// A `file://` `external` has the scheme stripped.
	#[test]
	fn test_external_strips_file_scheme() {
		assert_eq!(Fn(&json!({ "external": "file:///x" })).unwrap(), "/x");
	}

	/// A numeric argument is refused with the path error message.
	#[test]
	fn test_numeric_input_errors() {
		assert_eq!(
			Fn(&json!(42)).unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);
	}

	/// An object with no path field is refused with the path error message.
	#[test]
	fn test_empty_object_errors() {
		assert_eq!(
			Fn(&json!({})).unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);
	}
}
