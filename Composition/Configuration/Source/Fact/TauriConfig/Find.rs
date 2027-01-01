//! # MountainComposition::Fact::TauriConfig::Find: Find one selected key in the parsed fact rows.

/// Find one selected key in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed: &'a [Common::TauriConfig::Row::Row],

	Key: &str,

	At: &Path,
) -> Result<&'a Common::TauriConfig::Row::Row, String> {
	Parsed.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("{}: {Key} is not in the Tauri config fact", At.display())
	})
}

use std::path::Path;
