//! # LibraryMountain::Wiring::Topology::Graph: folded wiring graph

/// Fold and validate the `$executeCommand` wiring graph.
///
/// # Errors
///
/// Returns the fold failure text when a node is unnamed, an edge has a
/// dangling endpoint, or the graph contains a cycle, and the validation error
/// when a folded endpoint is missing.
pub fn Fn() -> Result<Connective, String> {
	let Folded = Connective::Fold(super::Nodes::Fn(), super::Connections::Fn())
		.map_err(|Why| Why.Text())?;

	Folded.Validate()?;

	Ok(Folded)
}

use Compositional::Graph::Structure::Connective::StructureConnective as Connective;
