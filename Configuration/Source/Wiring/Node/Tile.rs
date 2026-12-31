//! # LibraryMountain::Wiring::Node::Tile: tile invocation node

/// The tile invocation node.
pub fn Fn() -> Node {
	Node::Invocation(crate::Wiring::Constants::Tile::Tile::Const.to_string())
}

use Compositional::Graph::Vocabulary::Node::VocabularyNode as Node;
