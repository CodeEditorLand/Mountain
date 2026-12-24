//! # LibraryMountain::Wiring::Node::Tile: tile invocation node

use Compositional::Graph::Node;

/// The tile invocation node.
pub fn Fn() -> Node {
	Node::Invocation(crate::Wiring::Constants::Tile::Tile::Const.to_string())
}
