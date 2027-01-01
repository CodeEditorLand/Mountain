//! # LibraryMountain::Wiring::Node::Contract: generated surface contract node

/// The generated surface contract node.
pub fn Fn() -> Node::Struct {
	Node::From_Kind::Fn(
		"capability",
		&(crate::Wiring::Constants::Graph::Contract::Const.to_string(),),
	)
	.expect("capability node")
}

use Compositional::Graph::Vocabulary::Node;
