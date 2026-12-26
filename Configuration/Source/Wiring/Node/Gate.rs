//! # LibraryMountain::Wiring::Node::Gate: feature gate node

/// The `Water_Generated` feature gate node.
pub fn Fn() -> Node {

	Node::Guard(crate::Wiring::Constants::Graph::Gate::Const.to_string())
}

use Compositional::Graph::Vocabulary::Node::Enum as Node;
