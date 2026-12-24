//! # LibraryMountain::Wiring::Topology::Impact: transitive dependents

/// The node and every node that transitively depends on it, sorted by
/// canonical key.
///
/// A `Guards` edge makes the guarded node depend on the guard; every other
/// edge makes the source depend on the destination.
///
/// A node not present in `Graph` has an empty impact.
pub fn Fn(Graph:&Connective, Target:&Node) -> Vec<Node> {
	let mut Seen = Vec::new();

	if !Graph.Has(Target) {
		return Seen;
	}

	Seen.push(Target.clone());

	let mut Index = 0;

	while Index < Seen.len() {
		let Current = Seen[Index].clone();

		Index += 1;

		for Each in &Graph.Connections {
			let (Dependent, Dependency) = if Each.Edge == Edge::Guards {
				(&Each.To, &Each.From)
			} else {
				(&Each.From, &Each.To)
			};

			if Dependency != &Current {
				continue;
			}

			if !Seen.iter().any(|Known| Known == Dependent) {
				Seen.push(Dependent.clone());
			}
		}
	}

	Seen.sort_by_key(Node::Key);

	Seen.dedup();

	Seen
}

use Compositional::Graph::Structure::Connective::Struct as Connective;
use Compositional::Graph::Vocabulary::Edge::Enum as Edge;
use Compositional::Graph::Vocabulary::Node::Enum as Node;
