//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::SourceURI::Fn: SourceURI

/// Converts a DAP `Source` into the URI string returned by
/// `debug:asDebugSourceUri`.
pub(super) fn Fn(Source:&Value, SessionID:&str) -> Value {
	let SourceReference = M!(Numbered(Source, "sourceReference", 0));

	if SourceReference > 0 {
		return json!(format!(
			"debug:sourceReference?sourceReference={}{}",
			SourceReference,
			(match SessionID.is_empty() {
				true => String::new(),

				false => format!("&session={}", SessionID),
			})
		));
	}

	let Some(Path) =
		M!(Source |> Key("path") |> Texted).filter(|Text| !Text.is_empty())
	else {
		return Value::Null;
	};

	if Path.contains("://") {
		return json!(Path);
	}

	match url::Url::from_file_path(Path) {
		Ok(URL) => json!(URL.as_str()),

		Err(_) => {
			json!(Hosted::URL::File::Fn(&Hosted::Path::Slash::Fn(Path)))
		},
	}
}

use serde_json::{Value, json};
