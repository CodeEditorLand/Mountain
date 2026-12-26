//! # LibraryMountain::VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::URIToPath: URI string to path

/// Converts a `file://` URI string (or a bare path) to a native path string.
pub(super) fn Fn(Text:&str) -> String {

	if Text.starts_with("file://") {
		return crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Text)
			.to_string_lossy()
			.into_owned();
	}

	Text.to_string()
}
