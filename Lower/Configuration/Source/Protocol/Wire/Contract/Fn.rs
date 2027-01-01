//! # Protocol::Wire::Contract::Fn: the two sides' difference, by wire name.

/// The two sides' difference, by wire name.
///
/// # Errors
///
/// Returns the error from `Declared` when the caller's declaration cannot be
/// read or declares no provider wire.
pub fn Fn(
	Root: &Path,

	Provider: &[Provider::ModelProvider],
) -> Result<(Vec<String>, Vec<String>), Vec<String>> {
	let Declared = Declared(Root)?;

	let Ours: BBTreeSet<String> =
		Provider.iter().map(|Each| Each.Wire.clone()).collect();

	Ok((
		{
			let Eliminated: Vec<String> =
				Ours.difference(&Declared).cloned().collect();

			Eliminated
		},
		{
			let Eliminated: Vec<String> =
				Declared.difference(&Ours).cloned().collect();

			Eliminated
		},
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Declared::Fn as Declared;
use crate::Track::Model::Provider;
