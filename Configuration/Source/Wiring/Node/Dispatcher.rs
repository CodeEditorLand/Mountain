//! # LibraryMountain::Wiring::Node::Dispatcher: RPC method dispatcher node

use Compositional::Graph::Vocabulary::Node::Enum as Node;

/// The RPC method dispatcher node.
pub fn Fn() -> Node {
	Node::Operation(
		crate::Wiring::Constants::Graph::Dispatch::Const.to_string(),
	)
}
