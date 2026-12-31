//! # LibraryMountain::Wiring::Node::Dispatcher: RPC method dispatcher node

/// The RPC method dispatcher node.
pub fn Fn() -> Node {
	Node::Operation(
		crate::Wiring::Constants::Graph::Dispatch::Const.to_string(),
	)
}

use Compositional::Graph::Vocabulary::Node::VocabularyNode as Node;
