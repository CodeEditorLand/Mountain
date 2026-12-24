//! # LibraryMountain::VSCode::base::common::uri::URI::file::FromRequest: request parameter path
//!
//! ## Contract
//!
//! - `Fn(Params) -> PathBuf`: reads a bare string or a `{ "uri": ... }` object
//!   parameter and converts it with `ToPath::Fn`.

/// Reads a bare string or `{ "uri": ... }` parameter as a native path.
///
/// This is the filesystem-path counterpart of the generated `Uri_Value`
/// shape: a `file://` URI is decoded through `Url::to_file_path` instead of
/// having its literal prefix removed, which left `/C:/...` on Windows.
pub fn Fn(Params:&serde_json::Value) -> std::path::PathBuf {
	let Raw = Params
		.as_str()
		.or_else(|| Params.get("uri").and_then(serde_json::Value::as_str))
		.unwrap_or("");

	super::ToPath::Fn(Raw)
}
