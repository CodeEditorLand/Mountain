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
//! - Delegates the single Windows drive/case/separator implementation to
//!   `Hosted::URL::Fs_Path::{Fn, Fn_With}`.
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

	let Scheme = M!(Texted(Components, "scheme", ""));

	let Authority = M!(Texted(Components, "authority", ""));

	let Path = M!(Texted(Components, "path", ""));

	Hosted::URL::Fs_Path::Fn_With(
		&Scheme,

		&Authority,

		&Path,

		KeepDriveLetterCasing,
	)
}

/// Surface id constant.
#[path = "fsPath/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "fsPath/Test.rs"]
mod Test;

use serde_json::Value;
