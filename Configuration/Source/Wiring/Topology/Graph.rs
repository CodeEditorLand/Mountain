//! # LibraryMountain::Wiring::Topology::Graph: folded wiring graph

/// Fold and validate the `$executeCommand` wiring graph.
///
/// # Errors
///
/// Returns the fold failure text when a node is unnamed, an edge has a
/// dangling endpoint, or the graph contains a cycle, and the validation error
/// when a folded endpoint is missing.
pub fn Fn() -> Result<Connective::Struct, String> {
	let Folded =
		Connective::Fold::Fn(super::Nodes::Fn(), super::Connections::Fn())
			.map_err(|Why| Why.Text())?;

	Connective::Validate::Fn(&Folded)?;

	Ok(Folded)
}

use Compositional::Graph::Structure::Connective;
