//! # LibraryMountain::Wiring::Node::Contract: generated surface contract node

/// The generated surface contract node.
pub fn Fn() -> Node {
	Node::Capability(
		crate::Wiring::Constants::Graph::Contract::Const.to_string(),
	)
}

use Compositional::Graph::Vocabulary::Node::VocabularyNode as Node;
