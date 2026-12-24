//! # LibraryMountain::Wiring::Node::Contract: generated surface contract node

use Compositional::Graph::Vocabulary::Node::Enum as Node;

/// The generated surface contract node.
pub fn Fn() -> Node {
	Node::Capability(crate::Wiring::Constants::Graph::Contract::Const.to_string())
}
