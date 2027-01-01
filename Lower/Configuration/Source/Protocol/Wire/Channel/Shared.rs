//! # Protocol::Wire::Channel::Shared: the channel names one operation set also declares.

/// The channel names one operation set also declares.
///
/// # Errors
///
/// Returns the error from `Declared` when the channel table cannot be read or
/// declares no channel wire.
pub fn Fn(
	Root: &Path,

	Operation: &[String],
) -> Result<(usize, Vec<String>), Vec<String>> {
	let Declared = Declared(Root)?;

	let Shared: Vec<String> = Operation
		.iter()
		.filter(|Each| Declared.contains(*Each))
		.cloned()
		.collect();

	Ok((Declared.len(), Shared))
}

use std::path::Path;

use super::Declared::Fn as Declared;
