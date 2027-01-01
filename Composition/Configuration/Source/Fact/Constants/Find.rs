//! # MountainComposition::Fact::Constants::Find: Find one selected symbol in the parsed fact rows.

/// Find one selected symbol in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed: &'a [Store::Upstream::Constant::Type],

	Symbol: &str,

	At: &Path,
) -> Result<&'a Store::Upstream::Constant::Type, String> {
	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the constants fact", At.display())
	})
}

use std::path::Path;
