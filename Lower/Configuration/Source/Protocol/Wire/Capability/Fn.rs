//! # Protocol::Wire::Capability::Fn: derive the upstream identity of every registration.

/// Derives the upstream identity of every registration.
///
/// # Errors
///
/// Returns a message naming the surface path when it cannot be read.
pub fn Fn(
	Editor: &Path,

	Provider: &[Provider::ModelProvider],
) -> Result<Vec<WireCapability>, Vec<String>> {
	let Path = Editor.join(SURFACE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Surface = Surface(&Text);

	let mut Out: Vec<WireCapability> = Vec::new();

	for Each in Provider {
		// VS Code spells some provider types with a `Document` prefix
		// (`DocumentColorProvider` for the `Color` kind) and some in the
		// singular (`ReferenceProvider` for `References`), so all three
		// spellings are candidates for the same kind.
		let Stem =
			Each.Provider.strip_suffix('s').unwrap_or(Each.Provider.as_str());

		let Documented = format!("Document{}", Each.Provider);

		let Candidates: Vec<&(String, String, usize)> = Surface
			.iter()
			.filter(|(_, Type, _)| {
				Type.starts_with(Each.Provider.as_str())
					|| Type.starts_with(Stem)
					|| Type.starts_with(Documented.as_str())
			})
			.collect();

		let Exact: Vec<&(String, String, usize)> = Candidates
			.iter()
			.filter(|(_, Type, _)| {
				let Name =
					Type.strip_suffix("Provider").unwrap_or(Type.as_str());

				Name == Each.Provider.as_str()
					|| Name == Stem
					|| Name == Documented.as_str()
			})
			.copied()
			.collect();

		let Selected = match (Exact.len(), Candidates.len()) {
			(1, _) => Some(Exact[0]),

			(0, 1) => Some(Candidates[0]),

			_ => None,
		};

		Out.push(WireCapability {
			API: Selected.map(|(Method, ..)| Method.clone()),

			Evidence: Selected.map(|(_, _, Line)| format!("{SURFACE}:{Line}")),

			Kind: Each.Provider.clone(),

			Wire: Each.Wire.clone(),
		});
	}

	Ok(Out)
}

use std::path::Path;

use super::{
	Parse::Fn as Surface,
	Struct::WireCapability,
	Surface::Const as SURFACE,
};
use crate::Track::Model::Provider;
