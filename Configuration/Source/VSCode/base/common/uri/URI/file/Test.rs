//! # LibraryMountain::VSCode::base::common::uri::URI::file::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `URI.file` parity (`uri.test.ts:14-49`, `292-364`) for
//!   relative paths, path-as-path handling, UNC authorities, Windows drive
//!   forms and `fsPath` (`ToPath`/`DriveForm`).
//!
//! ## Limits
//!
//! - Windows path-spelling assertions run only on Windows; relative-path and
//!   path-as-path assertions run on every platform.

/// `URI.file` always yields a leading slash and never normalizes the path.
#[test]
fn RelativePathsGetLeadingSlash() {
	for (Input, Expected) in [
		("a.file", "/a.file"),
		("foo/bar", "/foo/bar"),
		("./foo/bar", "/./foo/bar"),
		("/foo/bar", "/foo/bar"),
		("", "/"),
	] {
		let Payload = Fn(Input);

		assert_eq!(Payload["scheme"], json!("file"));

		assert_eq!(Payload["authority"], json!(""), "authority of {Input}");

		assert_eq!(Payload["path"], json!(Expected), "path of {Input}");

		assert_eq!(Payload["query"], json!(""));

		assert_eq!(Payload["fragment"], json!(""));
	}
}

/// The argument is a path, not a URI: scheme-like text is kept literally.
#[test]
fn ArgumentIsPathNotUri() {
	let Payload = Fn("file://path/to/file");

	assert_eq!(Payload["scheme"], json!("file"));

	assert_eq!(Payload["authority"], json!(""));

	assert_eq!(Payload["path"], json!("/file://path/to/file"));

	let Literal_Percent = Fn("/foo/%A0.txt");

	assert_eq!(Literal_Percent["path"], json!("/foo/%A0.txt"));

	let Encoded = Fn("/foo/%2e.txt");

	assert_eq!(Encoded["path"], json!("/foo/%2e.txt"));
}

/// On Windows, backslashes normalize and the drive letter keeps its case in
/// `path`; `fsPath` (`ToPath`/`DriveForm`) lowercases it like VS Code.
#[cfg(windows)]
#[test]
fn WindowsDrivePathAndFsPath() {
	let Upper = Fn("C:/win/path");

	assert_eq!(Upper["path"], json!("/C:/win/path"));

	let Lower = Fn("c:/win/path");

	assert_eq!(Lower["path"], json!("/c:/win/path"));

	let Backslash = Fn("c:\\win\\path");

	assert_eq!(Backslash["path"], json!("/c:/win/path"));

	let Mixed = Fn("C:\\win/path");

	assert_eq!(Mixed["path"], json!("/C:/win/path"));

	let Trailing = Fn("c:/win/path/");

	assert_eq!(Trailing["path"], json!("/c:/win/path/"));

	// `fsPath` parity (uri.test.ts:32-40): lowercased drive letter and native
	// separators, whether the input is a file:// URL or a bare URI path.
	assert_eq!(
		ToPath::Fn("file:///C:/win/path"),
		std::path::PathBuf::from("c:\\win\\path")
	);

	assert_eq!(
		ToPath::Fn("file:///c:/win/path/"),
		std::path::PathBuf::from("c:\\win\\path\\")
	);

	assert_eq!(
		ToPath::Fn(&Upper["path"].as_str().unwrap().to_string()),
		std::path::PathBuf::from("c:\\win\\path")
	);

	assert_eq!(
		DriveForm::Fn("/C:/win/path"),
		Some("c:\\win\\path".to_string())
	);
}

/// UNC paths carry the host as authority and always have a `/` path.
#[test]
fn UncAuthorityAndRootPath() {
	let Unc = Fn("//shares/files/c%23/p.cs");

	assert_eq!(Unc["scheme"], json!("file"));

	assert_eq!(Unc["authority"], json!("shares"));

	assert_eq!(Unc["path"], json!("/files/c%23/p.cs"));

	let Host_Only = Fn("//shares");

	assert_eq!(Host_Only["authority"], json!("shares"));

	assert_eq!(Host_Only["path"], json!("/"));

	let Host_Slash = Fn("//shares/");

	assert_eq!(Host_Slash["authority"], json!("shares"));

	assert_eq!(Host_Slash["path"], json!("/"));
}

/// Windows UNC inputs normalize backslashes and keep literal `%` text.
#[cfg(windows)]
#[test]
fn WindowsUncAndLiteralPercent() {
	let Unc = Fn("\\\\localhost\\c$\\GitDevelopment\\express");

	assert_eq!(Unc["scheme"], json!("file"));

	assert_eq!(Unc["authority"], json!("localhost"));

	assert_eq!(Unc["path"], json!("/c$/GitDevelopment/express"));

	let Literal = Fn("c:\\test with %\\path");

	assert_eq!(Literal["path"], json!("/c:/test with %/path"));

	let Escaped = Fn("c:\\test with %25\\path");

	assert_eq!(Escaped["path"], json!("/c:/test with %25/path"));

	let Unicode = Fn("\\\\shäres\\path\\c#\\plugin.json");

	assert_eq!(Unicode["authority"], json!("shäres"));

	assert_eq!(Unicode["path"], json!("/path/c#/plugin.json"));
}

/// Windows `fsPath` for UNC shares becomes a native `\\server\share` path.
#[cfg(windows)]
#[test]
fn WindowsFsPathUnc() {
	assert_eq!(
		ToPath::Fn("file://monacotools/folder/isi.txt"),
		std::path::PathBuf::from("\\\\monacotools\\folder\\isi.txt")
	);

	assert_eq!(
		ToPath::Fn("file://shares/files/c%23/p.cs"),
		std::path::PathBuf::from("\\\\shares\\files\\c#\\p.cs")
	);
}

use serde_json::json;

#[cfg(windows)]
use super::{DriveForm, ToPath};
use super::Fn;
