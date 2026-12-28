//! # LibraryMountain::Wiring::Topology::Nodes: every wiring graph node

/// Every node declared by the `$executeCommand` wiring graph.
pub fn Fn() -> Vec<Node> {

	vec![
		crate::Wiring::Node::Tile::Fn(),

		crate::Wiring::Node::Family::Fn(),

		crate::Wiring::Node::Dispatcher::Fn(),

		crate::Wiring::Node::Gap_Table::Fn(),

		crate::Wiring::Node::Handler_Table::Fn(),

		crate::Wiring::Node::Method_Table::Fn(),

		crate::Wiring::Node::Dispatch_Table::Fn(),

		crate::Wiring::Node::Contract::Fn(),

		crate::Wiring::Node::Gate::Fn(),
	]
}

use Compositional::Graph::Vocabulary::Node::Enum as Node;
