//! # LibraryMountain::Wiring::Topology::Impact: transitive dependents

/// The node and every node that transitively depends on it, sorted by
/// canonical key.
///
/// A `Guards` edge makes the guarded node depend on the guard; every other
/// edge makes the source depend on the destination.
///
/// A node not present in `Graph` has an empty impact.
pub fn Fn(Graph: &Connective, Target: &Node) -> Vec<Node> {
	let mut Seen = Vec::new();

	if !Connective_Has(Graph, Target) {
		return Seen;
	}

	Seen.push(Target.clone());

	let mut Index = 0;

	while Index < Seen.len() {
		let Current = Seen[Index].clone();

		Index += 1;

		for Each in &Graph.Body.Connections {
			let (Dependent, Dependency) = if Each.Body.Edge == Edge::Guards {
				(&Each.Body.To, &Each.Body.From)
			} else {
				(&Each.Body.From, &Each.Body.To)
			};

			if Dependency != &Current {
				continue;
			}

			if !Seen.iter().any(|Known| Known == Dependent) {
				Seen.push(Dependent.clone());
			}
		}
	}

	Seen.sort_by_key(Node_Key);

	Seen.dedup();

	Seen
}

use Compositional::Graph::{
	Structure::Connective::{Has::Fn as Connective_Has, Struct as Connective},
	Vocabulary::{
		Edge::VocabularyEdge as Edge,
		Node::{Key::Fn as Node_Key, Struct as Node},
	},
};
