//! # LibraryMountain::VSCode::base::common::uri::URI::fsPath: decoded URI payload to filesystem path
//!
//! ## Contract
//!
//! - `Fn(<Components>) -> String`: computes the `fsPath` of a decoded URI
//!   payload (`{scheme, authority, path, ...}`) exactly like VS Code's
//!   `uriToFsPath(uri, false)` (`uri.ts:643-668`):
//!   - a `file` URI with a non-empty authority and a path longer than one
//!     UTF-16 code unit becomes `//<authority><path>` (UNC form);
//!   - otherwise a path starting with `/X:` or `X:` (ASCII letter) has its
//!     drive letter lowercased and, for the `/X:` form, the leading slash
//!     dropped;
//!   - on Windows every `/` becomes `\`; on other platforms `/` is kept.
//! - `Fn_With(<Components>, KeepDriveLetterCasing) -> String`: keeps the drive
//!   letter case when `KeepDriveLetterCasing` is true (`uriToFsPath(uri,
//!   true)`, used by `URI.joinPath`), otherwise matches `Fn`.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/fsPath` (upstream
//!   counterpart: `vs/base/common/uri.ts` `URI#fsPath`, `uriToFsPath`).
//!
//! ## Limits
//!
//! - Does not validate the path or check that the file exists.
//! - Missing or non-string fields are treated as empty.

/// Computes `fsPath` with the drive letter lowercased.
pub fn Fn(Components:&Value) -> String { Fn_With(Components, false) }

/// Computes `fsPath`, optionally keeping the drive letter case.
pub fn Fn_With(Components:&Value, KeepDriveLetterCasing:bool) -> String {
	let Scheme = Components.get("scheme").and_then(Value::as_str).unwrap_or("");

	let Authority =
		Components.get("authority").and_then(Value::as_str).unwrap_or("");

	let Path = Components.get("path").and_then(Value::as_str).unwrap_or("");

	let mut Value_:String;

	if !Authority.is_empty()
		&& Path.encode_utf16().count() > 1
		&& Scheme == "file"
	{
		Value_ = format!("//{}{}", Authority, Path);
	} else {
		let Bytes = Path.as_bytes();

		if Bytes.len() >= 3
			&& Bytes[0] == b'/'
			&& Bytes[1].is_ascii_alphabetic()
			&& Bytes[2] == b':'
		{
			if KeepDriveLetterCasing {
				Value_ = Path[1..].to_string();
			} else {
				Value_ = format!(
					"{}:{}",
					(Bytes[1] as char).to_ascii_lowercase(),
					&Path[2..]
				);
			}
		} else {
			Value_ = Path.to_string();
		}
	}

	#[cfg(windows)]
	{
		Value_ = Value_.replace('/', "\\");
	}

	Value_
}

/// Surface id constant.
#[path = "fsPath/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "fsPath/Test.rs"]
mod Test;

use serde_json::Value;
