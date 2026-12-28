//! # WindowDialogs::Dialog::ShowOpenDialog::DefaultPath_Of: default path reader

/// Converts the ext-host `defaultUri`/DTO `defaultPath` into a path string.
pub(crate) fn Fn(Options:&Value) -> Option<String> {

	if let Some(Path) = M!(Options |> Key("defaultPath") |> Texted) {
		if !Path.is_empty() {
			return Some(Path.to_string());
		}
	}

	let Raw =
		Options.get("defaultUri").or_else(|| Options.get("defaultPath"))?;

	if let Some(Text) = Raw.as_str() {
		if Text.is_empty() {
			return None;
		}

		if Text.starts_with("file://") {
			return Some(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(Text)
					.to_string_lossy()
					.to_string(),
			);
		}

		return Some(Text.to_string());
	}

	let Map = Raw.as_object()?;

	if let Some(FSPath) = M!(Map |> Key("fsPath") |> Texted) {
		if !FSPath.is_empty() {
			return Some(FSPath.to_string());
		}
	}

	let Path = M!(Map |> Key("path") |> Texted)?;

	if Path.is_empty() {
		return None;
	}

	// VS Code `URIComponents.path` for a Windows drive URI is `/c:/...`;
	// native dialogs expect `c:/...`.
	let Normalized = match Path.as_bytes() {
		[b'/', Drive, b':', ..] if Drive.is_ascii_alphabetic() => &Path[1..],

		_ => Path,
	};

	match M!(Map |> Key("scheme") |> Texted) {
		Some("file") | None => Some(Normalized.to_string()),

		Some(Scheme) => Some(format!("{}:{}", Scheme, Normalized)),
	}
}

use serde_json::Value;
