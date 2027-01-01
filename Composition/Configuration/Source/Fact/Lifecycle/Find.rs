//! # MountainComposition::Fact::Lifecycle::Find: Find one selected symbol in the parsed fact rows.

/// Find one selected symbol in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed: &'a [Common::LifecyclePhase::Row::Row],

	Symbol: &str,

	At: &Path,
) -> Result<&'a Common::LifecyclePhase::Row::Row, String> {
	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the lifecyclePhase fact", At.display())
	})
}

use std::path::Path;
