//! # LibraryMountain::VSCode::base::common::uri::URI::file: `file://` URI from a
//! path
//!
//! ## Contract
//!
//! - `Fn(Path:S) -> Value` (where `S: AsRef<str>`): builds the URI payload
//!   object `{scheme: "file", authority, path, query: "", fragment: ""}` and
//!   stamps `$mid: 1` through `toJSON::Fn`.
//! - `MUST` put `path` in URI form without percent-encoding: a Windows drive
//!   path becomes `/C:/...` with forward slashes, and a UNC path carries its
//!   host in `authority` (VS Code's URI `path` is decoded; its `uriToFsPath`
//!   only recognises the `/C:/...` drive form).
//! - `URL::Fn(Path: &Path) -> String`: renders a filesystem path as a canonical
//!   `file://` URL string through `url::Url::from_file_path`, so a Windows drive
//!   path becomes `file:///C:/...` rather than the unparseable `file://C:\...`
//!   a literal prefix produces.
//! - `ToPath::Fn(Text: &str) -> PathBuf`: converts a `file://` URI string to a
//!   native path through `url::Url::to_file_path` (percent escapes and the
//!   Windows `/C:/...` drive form decoded), and on Windows converts a bare URI
//!   path (`/C:/...`, `//server/share`) to its native form; other values pass
//!   through verbatim.
//! - `FromRequest::Fn(Params: &Value) -> PathBuf`: reads a bare string or a `{
//!   "uri": ... }` object parameter and converts it with `ToPath::Fn`.
//! - `Components::Fn(Text) -> (String, String)`: splits a filesystem path (or `file://`
//!   URL) into `(authority, path)` in decoded URI form.
//! - `DriveForm::Fn(Text) -> Option<String>`: on Windows converts a `/C:/...`
//!   URI drive form to its native spelling.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/file`.
//!
//! ## Limits
//!
//! - Does not check that `Path` is absolute or exists; a relative path keeps
//!   its relative spelling.
//! - Does not encode spaces, `#`, `?` or non-ASCII characters; the renderer
//!   receives the decoded string.

/// Builds a tagged `file` URI component for `Path` in URI form.
pub fn Fn<S:AsRef<str>>(Path:S) -> Value {

	let (Authority, URIPath) = Components::Fn({
		let Eliminated:&str = Path.as_ref();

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

use serde_json::{Value, json};

use crate::VSCode::base::common::uri::URI::toJSON;
