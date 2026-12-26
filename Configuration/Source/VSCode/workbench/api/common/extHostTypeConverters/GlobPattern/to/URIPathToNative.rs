//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::URIPathToNative: URI path to native path

/// Converts a VS Code `baseUri.path` value to a native path string. On
/// Windows the URI drive form is `/C:/...`; the leading slash and forward
/// separators are URI syntax, not a filesystem path.
pub(super) fn Fn(Text:&str) -> String {

	if let Some(Native) =
		crate::VSCode::base::common::uri::URI::file::DriveForm::Fn(Text)

	{
		return Native;
	}

	Text.to_string()
}
