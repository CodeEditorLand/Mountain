//! # LibraryMountain::Wiring::Node::Family: RPC family resolver node

use Compositional::Graph::Node;

/// The RPC family resolver node.
pub fn Fn() -> Node {
	Node::Operation(crate::Wiring::Constants::Graph::Family::Const.to_string())
}
