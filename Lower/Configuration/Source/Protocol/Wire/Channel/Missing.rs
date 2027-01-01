//! # Protocol::Wire::Channel::Missing: the difference between declared and dispatched channels.

/// The difference between what Common declares and what Mountain dispatches.
///
/// # Errors
///
/// Returns the error from `Declared` or `Protocol::Wire::Dispatch::Fn::Fn` when
/// either source cannot be read or yields no channel names.
pub fn Fn(
	Root:&Path,
) -> Result<(usize, Vec<String>, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Dispatch = crate::Protocol::Wire::Dispatch::Fn::Fn(Root)?;

	let Dispatched = Dispatch.difference(&Declared).cloned().collect();

	let Undispatched = Declared.difference(&Dispatch).cloned().collect();

	Ok((Declared.len(), Dispatched, Undispatched))
}

use std::path::Path;

use super::Declared::Fn as Declared;
