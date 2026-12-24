//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn: extract a path from a VS Code argument
//!

use serde_json::Value;

use super::NormalizeURIPath::Fn as NormalizeURIPath;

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
