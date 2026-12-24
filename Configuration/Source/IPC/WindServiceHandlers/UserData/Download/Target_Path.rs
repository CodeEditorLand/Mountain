//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Download::Target_Path::Fn: Target_Path
//!

/// Returns the destination path from a string, `file:` URI or `{ path }`
/// object.
pub(super) fn Fn(Value:&Value) -> Option<std::path::PathBuf> {
	let Raw = match Value {
		Value::String(Text) => Text.clone(),

		Other => Other.get("path")?.as_str()?.to_string(),
	};

	match url::Url::parse(&Raw) {
		Ok(Parsed) if Parsed.scheme() == "file" => {
			Parsed
				.to_file_path()
				.ok()
				.or_else(|| Some(std::path::PathBuf::from(Parsed.path())))
		},

		_ => Some(std::path::PathBuf::from(Raw)),
	}
}

use serde_json::Value;
