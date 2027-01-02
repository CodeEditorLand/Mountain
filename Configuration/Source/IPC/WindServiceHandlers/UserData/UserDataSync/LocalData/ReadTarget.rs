//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::ReadTarget: reads a JSON document at the URI path

/// Reads a JSON document at the URI path.
pub fn Fn(Uri: &str) -> Result<Value, String> {
	let Path = super::LocalPath::Fn(Uri)?;

	let Text = std::fs::read_to_string(&Path)
		.map_err(|Error| format!("{} unreadable: {Error}", Path.display()))?;

	serde_json::from_str::<Value>(&Text)
		.map_err(|Error| format!("{} is not JSON: {Error}", Path.display()))
}

use serde_json::Value;
