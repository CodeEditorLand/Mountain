//! # Protocol::Wire::Event::Missing: the emitted names the registry does not declare, and the reverse.

/// The emitted names the registry does not declare, and the reverse.
///
/// # Errors
///
/// Returns the error from `Declared` or `Emitted` when either side yields no
/// names.
pub fn Fn(Root:&Path) -> Result<(Vec<String>, Vec<String>), Vec<String>> {
	let Declared = Declared(Root)?;

	let Emitted = Emitted(Root)?;

	Ok((
		Emitted.difference(&Declared).cloned().collect(),
		Declared.difference(&Emitted).cloned().collect(),
	))
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use super::Declared::Fn as Declared;
use super::Emitted::Fn as Emitted;
