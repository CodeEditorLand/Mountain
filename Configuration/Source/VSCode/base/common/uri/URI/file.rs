//! # LibraryMountain::VSCode::base::common::uri::URI::file: `file://` URI from a
//! path
//!
//! ## Contract
//!
//! - `Fn(Path:S) -> Value` (where `S: AsRef<str>`): builds the URI payload
//!   object `{scheme: "file", authority, path, query: "", fragment: ""}` and
//!   stamps `$mid: 1` through `toJSON::Fn`.
//! - `Path` is treated as a filesystem path, never as a URI string, matching VS
//!   Code's `URI.file` (`uri.ts:307-332`): `file://path/to/file` becomes path `/file://path/to/file`,
//!   a relative `a.file` gets a leading slash (`/a.file`), and percent escapes
//!   are not decoded (`/foo/%A0.txt` stays literal).
//! - `MUST` put `path` in URI form without percent-encoding: on Windows a drive
//!   path becomes `/C:/...` with forward slashes and its drive-letter case
//!   preserved (VS Code's `URI#path`); a UNC path carries its host in
//!   `authority`. `ToPath::Fn`/`DriveForm::Fn` lowercase the drive letter for
//!   `fsPath` parity, and `URL::Fn` renders a canonical `file://` URL string.
//! - `URL::Fn(Path: &Path) -> String`: renders a filesystem path as a canonical
//!   `file://` URL string through `url::Url::from_file_path`, so a Windows drive
//!   path becomes `file:///C:/...` rather than the unparseable `file://C:\...`
//!   a literal prefix produces.
//! - `ToPath::Fn(Text: &str) -> PathBuf`: converts a `file://` URI string to a
//!   native path through `url::Url::to_file_path` (percent escapes and the
//!   Windows `/C:/...` drive form decoded, drive letter lowercased), and on
//!   Windows converts a bare URI path (`/C:/...`, `//server/share`) to its
//!   native form; other values pass through verbatim.
//! - `FromRequest::Fn(Params: &Value) -> PathBuf`: reads a bare string or a `{
//!   "uri": ... }` object parameter and converts it with `ToPath::Fn`.
//! - `Components::Fn(Text) -> (String, String)`: splits a filesystem path into
//!   `(authority, path)` in URI form following `URI.file`.
//! - `DriveForm::Fn(Text) -> Option<String>`: on Windows converts a `/C:/...`
//!   URI drive form to its native spelling with the drive letter lowercased.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/file`.
//!
//! ## Limits
//!
//! - Does not check that `Path` is absolute or exists; a relative path keeps
//!   its spelling after the leading slash (`./c/win/path` -> `/./c/win/path`)
//!   and is not normalized.
//! - Does not encode spaces, `#`, `?` or non-ASCII characters; the renderer
//!   receives the decoded string.
//! - Does not validate the way `_validateUri` does: `////foo` yields a path
//!   starting with `//` instead of throwing.

/// Builds a tagged `file` URI component for `Path` in URI form.
pub fn Fn<S: AsRef<str>>(Path: S) -> Value {
	let (Authority, URIPath) = Components::Fn({
		let Eliminated: &str = Path.as_ref();

		Eliminated
	});

	toJSON::Fn(json!({
		"authority": Authority,
		"fragment": "",
		"path": URIPath,
		"query": "",
		"scheme": "file",
	}))
}

/// Path splitter for the `file` URI builder.
#[path = "file/Components.rs"]
pub mod Components;

/// Windows URI drive-form conversion.
#[path = "file/DriveForm.rs"]
pub mod DriveForm;

/// Request parameter reader.
#[path = "file/FromRequest.rs"]
pub mod FromRequest;

/// Surface id constant.
#[path = "file/Surface.rs"]
pub mod Surface;

/// URI-to-native-path conversion.
#[path = "file/ToPath.rs"]
pub mod ToPath;

/// Native-path-to-URL rendering.
#[path = "file/URL.rs"]
pub mod URL;

#[cfg(test)]
#[path = "file/Test.rs"]
mod Test;

use serde_json::{Value, json};

use crate::VSCode::base::common::uri::URI::toJSON;
