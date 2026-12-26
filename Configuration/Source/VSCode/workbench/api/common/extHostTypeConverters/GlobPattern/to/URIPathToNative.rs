//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::URIPathToNative: URI path to native path
//!
//! ## Contract
//!
//! - `Fn(Text) -> String`: converts a VS Code URI `path` value to a native path
//!   string following `uriToFsPath` (`uri.ts:643-668`): on Windows a `/C:/...`
//!   drive form becomes `c:\...` (lowercased drive) and every other `/` becomes
//!   `\`; on other platforms the path is returned unchanged.
//!
//! ## Limits
//!
//! - Only a bare decoded path is handled; use `URI::fsPath::Fn` for a
//!   components object that carries an authority.

/// Converts a VS Code `baseUri.path` value to a native path string. On
/// Windows the URI drive form is `/C:/...`; the leading slash and forward
/// separators are URI syntax, not a filesystem path.
pub(super) fn Fn(Text:&str) -> String {
	if let Some(Native) =
		crate::VSCode::base::common::uri::URI::file::DriveForm::Fn(Text)
	{
		return Native;
	}

	#[cfg(windows)]
	{
		Text.replace('/', "\\")
	}

	#[cfg(not(windows))]
	{
		Text.to_string()
	}
}
