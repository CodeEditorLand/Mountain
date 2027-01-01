//! # LibraryMountain::Wiring::Node::Tile: tile invocation node

/// The tile invocation node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"invocation",
		&(crate::Wiring::Constants::Tile::Tile::Const.to_string()),
	)
	.expect("invocation node")
}

use Compositional::Graph::Vocabulary::Node;
