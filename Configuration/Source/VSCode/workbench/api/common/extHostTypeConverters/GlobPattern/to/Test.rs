//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts `GlobPattern` wire extraction: `ExtractGlobPattern` accepts a bare
//!   string, `{pattern}`, `{value}` and `{Pattern}`; `ExtractRelativeBase` accepts
//!   legacy `base`, a `file://` `baseUri` string, URI-components `baseUri`
//!   (through `fsPath` rules for UNC/drive paths), bare `{path}` and
//!   `{fsPath}`.
//!
//! ## Limits
//!
//! - Native separator expectations are built per platform; glob compilation is
//!   out of scope for these extraction helpers.

/// The glob string is read from each supported wire shape.
#[test]
fn GlobStringShapes() {

	assert_eq!(
		ExtractGlobPattern(&json!("**/*.rs")),

		Some("**/*.rs".to_string())
	);

	assert_eq!(
		ExtractGlobPattern(&json!({ "pattern": "*.ts", "base": "/x" })),

		Some("*.ts".to_string())
	);

	assert_eq!(
		ExtractGlobPattern(&json!({ "value": "legacy/*.js" })),

		Some("legacy/*.js".to_string())
	);

	assert_eq!(
		ExtractGlobPattern(&json!({ "Pattern": "Pascal/*.go" })),

		Some("Pascal/*.go".to_string())
	);

	assert_eq!(ExtractGlobPattern(&json!(42)), None);

	assert_eq!(ExtractGlobPattern(&json!({})), None);
}

/// Legacy `base`, `baseUri` string and `{fsPath}` shapes.
#[test]
fn RelativeBaseStrings() {

	assert_eq!(ExtractRelativeBase(&json!("**/*.rs")), None);

	assert_eq!(
		ExtractRelativeBase(
			&json!({ "base": "/tmp/project", "pattern": "*.rs" })
		),

		Some("/tmp/project".to_string())
	);

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": "file:///c:/Source/Z%C3%BCrich",
			"pattern": "*"
		})),

		Some(Native("c:/Source/Zürich"))
	);

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": { "fsPath": "c:\\verbatim\\path" },
			"pattern": "*"
		})),

		Some("c:\\verbatim\\path".to_string())
	);

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": { "path": "/plain/dir" },
			"pattern": "*"
		})),

		Some(Native("/plain/dir"))
	);
}

/// URI-components `baseUri` follows `fsPath` rules for UNC authorities and
/// drive letters on every platform.
#[test]
fn RelativeBaseUriComponents() {

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": { "scheme": "file", "authority": "server", "path": "/share/dir" },
			"pattern": "**/*"
		})),

		Some(Native("//server/share/dir"))
	);

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": { "scheme": "file", "authority": "", "path": "/C:/Proj" },
			"pattern": "**/*"
		})),

		Some(Native("c:/Proj"))
	);

	assert_eq!(
		ExtractRelativeBase(&json!({
			"baseUri": { "scheme": "untitled", "path": "Untitled-1" },
			"pattern": "*"
		})),

		Some(Native("Untitled-1"))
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

use super::{
	ExtractGlobPattern::Fn as ExtractGlobPattern,
	ExtractRelativeBase::Fn as ExtractRelativeBase,
};
