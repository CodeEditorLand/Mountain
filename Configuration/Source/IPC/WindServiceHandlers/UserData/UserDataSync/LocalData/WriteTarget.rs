//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::WriteTarget: writes a JSON document at the URI path through `Hosted::File::Writes::WriteAtomic`

/// Writes a JSON document at the URI path through `Hosted::File::Writes::WriteAtomic`.
pub fn Fn(Uri: &str, Document: &Value) -> Result<(), String> {
	let Path = super::LocalPath::Fn(Uri)?;

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Error| {
			format!("{} not created: {Error}", Parent.display())
		})?;
	}

	let Text = serde_json::to_string_pretty(Document)
		.map_err(|Error| format!("activity document not encoded: {Error}"))?;

	Hosted::File::Writes::WriteAtomic::Fn(&Path, &Text)
		.map_err(|Error| format!("{} not written: {Error}", Path.display()))
}

use serde_json::Value;
