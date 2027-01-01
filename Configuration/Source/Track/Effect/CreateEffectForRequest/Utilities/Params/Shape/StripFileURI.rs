//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::StripFileURI: file URI to path

/// Converts a `file://` URI (or bare path) to a native filesystem path.
///
/// A literal `file://` strip left `/C:/...` on Windows, which no file API
/// accepts; `URL::to_file_path` decodes the drive form and percent escapes.
pub fn Fn(input: &str) -> std::path::PathBuf {
	crate::VSCode::base::common::uri::URI::file::ToPath::Fn(input)
}
