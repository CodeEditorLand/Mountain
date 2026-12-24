//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::SourceURI::Fn: SourceURI
//!

use serde_json::{Value, json};

/// Converts a DAP `Source` into the URI string returned by
/// `debug:asDebugSourceUri`.
pub(super) fn Fn(Source:&Value, SessionID:&str) -> Value {
	let SourceReference =
		Source.get("sourceReference").and_then(Value::as_u64).unwrap_or(0);

	if SourceReference > 0 {
		let Session = match SessionID.is_empty() {
			true => String::new(),

			false => format!("&session={}", SessionID),
		};

		return json!(format!(
			"debug:sourceReference?sourceReference={}{}",
			SourceReference, Session
		));
	}

	let Some(Path) = Source
		.get("path")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
	else {
		return Value::Null;
	};

	if Path.contains("://") {
		return json!(Path);
	}

	match url::Url::from_file_path(Path) {
		Ok(Url) => json!(Url.as_str()),

		Err(_) => json!(format!("file://{}", Path.replace('\\', "/"))),
	}
}
