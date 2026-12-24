//! # LibraryMountain::Wiring::Node::Tile: tile invocation node

use Compositional::Graph::Vocabulary::Node::Enum as Node;

/// The tile invocation node.
pub fn Fn() -> Node {
	Node::Invocation(crate::Wiring::Constants::Tile::Tile::Const.to_string())
}
