//! # LibraryMountain::Wiring::Node::Family: RPC family resolver node

/// The RPC family resolver node.
pub fn Fn() -> Node {
	Node::Operation(crate::Wiring::Constants::Graph::Family::Const.to_string())
}

use Compositional::Graph::Vocabulary::Node::VocabularyNode as Node;
