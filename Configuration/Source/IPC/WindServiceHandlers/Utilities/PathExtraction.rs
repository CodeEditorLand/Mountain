//! # Mountain::IPC::WindServiceHandlers::Utilities::PathExtraction
//!
//! ## What this is
//!
//! Converts VS Code `URI`-shaped arguments (plain string, `fsPath`, `path`,
//! `file://` `external`) to platform-native paths: percent-decodes UTF-8,
//! remaps `/User/` to the userdata base, rewrites `/Static/Application/` to the
//! Sky target root and normalises Windows drive paths.
//!
//! ## What it refuses
//!
//! - Non-string/non-URI arguments: `"File path must be a string or URI object
//!   with path/fsPath field"`.

use serde_json::Value;

use super::{
	ApplicationRoot::Get::Fn as get_static_application_root,
	UserdataDir::Get::Fn as get_userdata_base_dir,
};
use crate::dev_log;

/// Extract a filesystem path from a VS Code argument.
/// VS Code sends URI objects `{ scheme: "file", path: "/C:/foo", fsPath:
/// "C:\\foo" }` but Mountain handlers expect platform-native path strings.
///
/// Windows URI paths have a leading slash: `/C:/Users/...` → strip it.
/// Unix paths start with `/` normally.
pub fn Fn(Argument:&Value) -> Result<String, String> {
	match M!(Argument |> Str) {
		Some(Path) => {
			return Ok(normalize_uri_path(Path));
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
				return Ok(normalize_uri_path(Path));
			}
		},

		None => {},
	}

	match M!(Argument |> Key("external") |> Texted) {
		Some(External) => {
			if External.starts_with("file://") {
				let Stripped = External.trim_start_matches("file://");

				return Ok(normalize_uri_path(Stripped));
			}
		},

		None => {},
	}

	Err("File path must be a string or URI object with path/fsPath field"
		.to_string())
}

fn normalize_uri_path(Path:&str) -> String {
	let Decoded = percent_decode(Path);

	let Resolved = resolve_userdata_path(&Decoded);

	let Resolved = resolve_static_application_path(&Resolved);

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

fn resolve_userdata_path(Path:&str) -> String {
	if !Path.starts_with("/User/") && Path != "/User" {
		return Path.to_string();
	}

	let UserDataBase = get_userdata_base_dir();

	let Resolved = format!("{}{}", UserDataBase, Path);

	dev_log!("vfs", "resolve_userdata: {} -> {}", Path, Resolved);

	Resolved
}

/// Map paths starting with /Static/Application/ to the real Sky Target
/// directory. Also accepts the leading-slash-less form - the WASM loader
/// (`vscode-oniguruma` → `onig.wasm`) resolves asset URLs relative to the
/// current document, which strips the leading slash before the path
/// reaches `file:read`. Without this branch, `tokio::fs::read` would be
/// called with a relative path and fail with ENOENT, breaking TextMate
/// syntax highlighting.
fn resolve_static_application_path(Path:&str) -> String {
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
			let Relative =
				Normalized.strip_prefix("/Static/Application").unwrap_or("");

			let Resolved = format!("{}/Static/Application{}", Root, Relative);

			dev_log!("vfs", "resolve_static: {} -> {}", Path, Resolved);

			Resolved
		},

		None => Path.to_string(),
	}
}

/// Decode percent-encoded characters in URI paths.
/// Handles: %20 (space), %23 (#), %25 (%), %5B ([), %5D (]), etc.
/// Decode percent-encoded characters in URI paths, handling multi-byte UTF-8
/// sequences correctly. Accumulates raw decoded bytes then validates as UTF-8,
/// falling back to lossy conversion for malformed sequences. Casting bytes
/// directly to `char` (the old approach) corrupts non-ASCII paths: bytes
/// >127 (accented names, CJK, etc.) became private-use codepoints instead
/// of valid UTF-8 characters, causing silent ENOENTs on every file op.
pub fn percent_decode(Input:&str) -> String {
	let mut DecodedBytes:Vec<u8> = Vec::with_capacity(Input.len());

	let Bytes = Input.as_bytes();

	let mut I = 0;

	while I < Bytes.len() {
		if Bytes[I] == b'%' && I + 2 < Bytes.len() {
			let High = hex_digit(Bytes[I + 1]);

			let Low = hex_digit(Bytes[I + 2]);

			match (High, Low) {
				(Some(H), Some(L)) => {
					DecodedBytes.push(H * 16 + L);

					I += 3;

					continue;
				},

				_ => {},
			}
		}

		DecodedBytes.push(Bytes[I]);

		I += 1;
	}

	String::from_utf8(DecodedBytes)
		.unwrap_or_else(|E| String::from_utf8_lossy(E.as_bytes()).into_owned())
}

fn hex_digit(Byte:u8) -> Option<u8> {
	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}

#[cfg(test)]
mod Test {

	use serde_json::json;

	use super::*;

	#[test]
	fn test_plain_string_passthrough() {
		assert_eq!(Fn(&json!("/tmp/plain.txt")).unwrap(), "/tmp/plain.txt");
	}

	#[test]
	fn test_fspath_preferred_over_path() {
		let Argument = json!({ "fsPath": "/tmp/from-fspath.txt", "path": "/tmp/from-path.txt" });

		assert_eq!(Fn(&Argument).unwrap(), "/tmp/from-fspath.txt");
	}

	#[test]
	fn test_path_percent_decoding() {
		let Argument = json!({ "path": "/tmp/caf%C3%A9%20menu.txt" });

		assert_eq!(Fn(&Argument).unwrap(), "/tmp/café menu.txt");
	}

	#[test]
	fn test_external_strips_file_scheme() {
		let Argument = json!({ "external": "file:///x" });

		assert_eq!(Fn(&Argument).unwrap(), "/x");
	}

	#[test]
	fn test_numeric_input_errors() {
		assert_eq!(
			Fn(&json!(42)).unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);
	}

	#[test]
	fn test_empty_object_errors() {
		assert_eq!(
			Fn(&json!({})).unwrap_err(),
			"File path must be a string or URI object with path/fsPath field"
		);
	}
}
