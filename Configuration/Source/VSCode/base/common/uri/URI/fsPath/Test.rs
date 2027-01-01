//! # LibraryMountain::VSCode::base::common::uri::URI::fsPath::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts VS Code `fsPath` / `uriToFsPath` parity (`uri.test.ts:32-60`,
//!   `207-215`, `338-341`, `439-453`, `717-724`) for drive letters, UNC
//!   authorities, malformed authorities and `KeepDriveLetterCasing`.
//!
//! ## Limits
//!
//! - Native separator assertions run only on Windows; the drive-letter and UNC
//!   spelling assertions run on every platform with the platform's separator.

/// Drive-letter paths are lowercased (except with `KeepDriveLetterCasing`) and
/// native separators are used on Windows (`uri.test.ts:32-48`).
#[test]
fn DriveLetterFsPath() {

	let Uri = file::Fn("C:/win/path");

	assert_eq!(FSPath(&Uri), Native("c:/win/path"));

	assert_eq!(FSPath(&file::Fn("c:/win/path/")), Native("c:/win/path/"));

	assert_eq!(FSPath(&file::Fn("/c:/win/path")), Native("c:/win/path"));

	assert_eq!(FSPath(&file::Fn("./c/win/path")), Native("/./c/win/path"));

	assert_eq!(FSPathWith(&Uri, true), Native("C:/win/path"));

	assert_eq!(
		FSPath(&parse::Fn("file:///C:/alex.txt")),

		Native("c:/alex.txt")
	);

	// `_` is not an ASCII letter, so no drive-letter normalization applies.
	assert_eq!(FSPath(&parse::Fn("file:///_:/path")), Native("/_:/path"));

	// An apostrophe in a user directory name is preserved.
	assert_eq!(
		FSPath(&parse::Fn(
			"file:///C:/Users/Abd-al-Haseeb's_Dell/Studio/database.ht.sqlite"
		)),

		Native("c:/Users/Abd-al-Haseeb's_Dell/Studio/database.ht.sqlite")
	);
}

/// UNC authorities become `//authority/path` (native `\\server\share` on
/// Windows) (`uri.test.ts:209-215`, `439-453`).
#[test]
fn UncAuthorityFsPath() {

	assert_eq!(
		FSPath(&parse::Fn("file://shares/files/c%23/p.cs")),

		Native("//shares/files/c#/p.cs")
	);

	assert_eq!(
		FSPath(&parse::Fn("file://monacotools/folder/isi.txt")),

		Native("//monacotools/folder/isi.txt")
	);

	assert_eq!(
		FSPath(&parse::Fn("file://monacotools1/certificates/SSL/")),

		Native("//monacotools1/certificates/SSL/")
	);

	assert_eq!(
		FSPath(&parse::Fn("file://localhost/c%24/GitDevelopment/express")),

		Native("//localhost/c$/GitDevelopment/express")
	);
}

/// A file URI whose authority is percent-encoded path text has no UNC path
/// and keeps its root (`uri.test.ts:51-60`).
#[test]
fn AuthorityWithoutPathIsNotUnc() {

	let Parsed =
		parse::Fn("file://%2Fhome%2Fticino%2Fdesktop%2Fcpluscplus%2Ftest.cpp");

	assert_eq!(
		Parsed["authority"],

		json!("/home/ticino/desktop/cpluscplus/test.cpp")
	);

	assert_eq!(Parsed["path"], json!("/"));

	assert_eq!(FSPath(&Parsed), Native("/"));
}

/// Decoded Unicode and percent escapes survive unchanged
/// (`uri.test.ts:217-222`, `439-453`).
#[test]
fn DecodedUnicodePath() {

	assert_eq!(
		FSPath(&parse::Fn(
			"file:///c:/Source/Z%C3%BCrich%20or%20Zurich%20(%CB%88zj%CA%8A%C9%99r%C9%AAk,/Code/resources/app/plugins"
		)),

		Native(
			"c:/Source/Zürich or Zurich (ˈzjʊərɪk,/Code/resources/app/plugins"
		)
	);
}

/// Non-file schemes do not use the UNC branch; only the drive-letter and
/// separator rules apply (`uriToFsPath` ignores the scheme outside UNC).
#[test]
fn NonFileScheme() {

	assert_eq!(FSPath(&parse::Fn("untitled:Untitled-1")), Native("Untitled-1"));

	assert_eq!(
		FSPath(&parse::Fn("git:/c:/repo/file.ts")),

		Native("c:/repo/file.ts")
	);

	assert_eq!(
		FSPath(
			&json!({ "scheme": "inmemory", "authority": "server", "path": "/a/b" })
		),

		Native("/a/b")
	);
}

/// Builds the platform-native spelling of a `/`-separated expected path.
fn Native(Expected:&str) -> String {

	#[cfg(windows)]
	{
		Expected.replace('/', "\\")
	}

	#[cfg(not(windows))]
	{
		Expected.to_string()
	}
}

use serde_json::json;

use crate::VSCode::base::common::uri::URI::{file, parse};

use super::{Fn as FSPath, Fn_With as FSPathWith};
